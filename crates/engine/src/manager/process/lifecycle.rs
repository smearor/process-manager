//! Lifecycle - `stop*`/`restart*` paths with grace periods,
//! SIGKILL escalation, dependencies and backoff handling.

use super::ProcessManager;
use crate::manager::ProcessManagerError;
use crate::manager::StopManyError;
use crate::process::Process;
use crate::process::RestartState;
use process_manager_model::Label;
use process_manager_model::ProcessConfig;
use process_manager_model::ProcessExitEvent;
use process_manager_model::ProcessId;
use process_manager_model::ProcessState;
use process_manager_model::SpawnSequence;
use process_manager_model::SpawnedAt;
use smearor_presentation_model::PresentationReport;
use smearor_rotation_model::RotationReport;
use smearor_theme_model::StyleReport;
use smearor_translucency_model::SurfaceReport;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;
use std::time::Instant;
use tracing::debug;
use tracing::error;
use tracing::warn;

impl ProcessManager {
    /// Stop (kill) a specific process by ID.
    ///
    /// Sends the configured kill signal via `nix::sys::signal::kill`,
    /// waits the grace period, then escalates to `SIGKILL` if still alive.
    /// Removes the process from the manager.
    pub fn stop(&self, id: ProcessId) -> Result<(), ProcessManagerError> {
        // Externals have no child handle to wait on - signal them and
        // let the bus-name release drop the entry (which emits the
        // `Stopped` event through `drop_external`).
        if let Some(external) = self.externals.get(&id) {
            let (pid, kill_signal) = (external.pid, external.config.kill_signal);
            drop(external);
            return nix::sys::signal::kill(nix::unistd::Pid::from_raw(pid as i32), kill_signal.to_nix_signal())
                .map_err(|e| ProcessManagerError::SignalFailed(pid, e.to_string()));
        }
        // Check if process is in Restarting state - just remove, no signal, no event
        {
            let process = self.processes.get(&id).ok_or(ProcessManagerError::NotFound(id))?;
            if process.state == ProcessState::Restarting {
                debug!("Process {} is in Restarting state, cancelling backoff and removing (no signal, no event)", id);
                drop(process);
                self.processes.remove(&id);
                return Ok(());
            }

            // Check if process is in Waiting state - remove without signal, emit Stopped event
            if process.state == ProcessState::Waiting {
                debug!("Process {} is in Waiting state, removing without signal, emitting Stopped event", id);
                let label = process.label.clone();
                let program_name = process.program_name.clone();
                let pid = process.pid;
                let restart_on_exit = process.config.restart_on_exit;
                let cascade_stop = process.config.cascade_stop;
                drop(process);
                self.processes.remove(&id);

                // Emit ProcessExitEvent with state: Stopped
                // The caller received a ProcessId and must be able to track
                // its lifecycle end, even if no OS process was ever spawned.
                if let Some(reaper) = &self.reaper {
                    let event = ProcessExitEvent {
                        id,
                        label,
                        program_name,
                        pid,
                        restart_on_exit,
                        exit_status: None,
                        state: ProcessState::Stopped,
                    };
                    if let Err(e) = reaper.try_send_exit_event(event) {
                        warn!("Failed to send exit event for Waiting process {}: {}", id, e);
                    }
                }

                // Cascade stop dependents if configured
                if cascade_stop {
                    let dependents = self.dependents(id);
                    if !dependents.is_empty() {
                        debug!("Process {} (Waiting) has cascade_stop=true, stopping {} dependent(s)", id, dependents.len());
                        for dep_id in dependents {
                            if let Err(e) = self.stop(dep_id) {
                                warn!("Failed to cascade-stop dependent {}: {}", dep_id, e);
                            }
                        }
                    }
                }

                return Ok(());
            }
        }

        let mut process = self.processes.remove(&id).ok_or(ProcessManagerError::NotFound(id))?.1;

        let kill_signal = process.config.kill_signal;
        let timeout = process.config.terminate_timeout;
        let pid = process.pid;
        let cascade_stop = process.config.cascade_stop;

        // 0. Mark as Stopping
        process.state = ProcessState::Stopping;

        // 1. Send kill signal (ignore ESRCH - process may have already exited)
        if let Err(e) = process.send_signal(kill_signal) {
            if e.raw_os_error() == Some(libc::ESRCH) {
                debug!("Process {} (pid={}) already exited, skipping signal", id, pid);
                process.join_readers(Duration::from_millis(500));
                return Ok(());
            }
            return Err(ProcessManagerError::SignalFailed(pid, e.to_string()));
        }

        // 2. Grace period - poll is_running()
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            if !process.is_running() {
                debug!("Process {} (pid={}) exited after signal", id, pid);
                process.join_readers(Duration::from_millis(500));
                return Ok(());
            }
            thread::sleep(Duration::from_millis(50));
        }

        // 3. Escalate to SIGKILL
        warn!("Process {} (pid={}) did not exit after {:?}, escalating to SIGKILL", id, pid, timeout);
        if let Err(e) = process.force_kill() {
            if e.raw_os_error() == Some(libc::ESRCH) {
                debug!("Process {} (pid={}) already exited before SIGKILL", id, pid);
                process.join_readers(Duration::from_millis(500));
                return Ok(());
            }
            return Err(ProcessManagerError::SignalFailed(pid, e.to_string()));
        }

        // Wait for SIGKILL to take effect (bounded - process may be in D state)
        let kill_deadline = Instant::now() + Duration::from_millis(500);
        while Instant::now() < kill_deadline {
            if process.child.as_mut().is_some_and(|child| child.try_wait().ok().flatten().is_some()) {
                break;
            }
            thread::sleep(Duration::from_millis(10));
        }
        if process.child.as_mut().is_some_and(|child| child.try_wait().ok().flatten().is_none()) {
            warn!("Process {} (pid={}) did not exit within 500ms after SIGKILL (may be in D state)", id, pid);
        }
        debug!("Process {} (pid={}) killed with SIGKILL", id, pid);
        process.join_readers(Duration::from_millis(500));

        // Cascade stop: if this process has cascade_stop = true, stop all
        // processes that depend on it (direct dependents via resolved_deps).
        if cascade_stop {
            let dependents = self.dependents(id);
            if !dependents.is_empty() {
                debug!("Process {} has cascade_stop=true, stopping {} dependent(s)", id, dependents.len());
                for dep_id in dependents {
                    // Recursively stop dependents - each dependent's cascade_stop
                    // is also checked, propagating the cascade through the chain.
                    if let Err(e) = self.stop(dep_id) {
                        warn!("Failed to cascade-stop dependent {}: {}", dep_id, e);
                    }
                }
            }
        }

        Ok(())
    }

    /// Stop multiple processes concurrently.
    ///
    /// Sends kill signals to all processes first, then waits for all grace
    /// periods in a single polling loop. Escalates to `SIGKILL` for any
    /// process that doesn't exit within its individual timeout. Worst case
    /// is a single max timeout, not N × timeout.
    fn stop_many(&self, ids: Vec<ProcessId>) -> Result<(), ProcessManagerError> {
        // 1. Remove all processes from the map.
        // Separate processes that have a real OS child (pid != 0) from
        // Waiting/Failed processes that were never spawned (pid == 0).
        // Sending a signal to pid 0 would broadcast it to the entire
        // process group, which is never intended.
        let mut entries: Vec<(Process, Instant)> = Vec::new();
        let mut no_signal: Vec<Process> = Vec::new();

        for id in ids {
            let Some((_, process)) = self.processes.remove(&id) else { continue };
            if process.pid == 0 {
                debug!("Process {} has pid=0 (Waiting/Failed), skipping signal in stop_many", process.id);
                no_signal.push(process);
            } else {
                let deadline = Instant::now() + process.config.terminate_timeout;
                entries.push((process, deadline));
            }
        }

        // Drop no-signal processes (no child to reap, no signal to send)
        drop(no_signal);

        if entries.is_empty() {
            return Ok(());
        }

        // 2. Send kill signal to all processes with a real PID.
        // Signal failures are logged - the process will escalate to SIGKILL
        // if still alive, so we don't record an error here.
        for (process, _) in &mut entries {
            process.state = ProcessState::Stopping;
            let kill_signal = process.config.kill_signal;
            let pid = process.pid;
            if let Err(e) = process.send_signal(kill_signal) {
                warn!("Failed to send signal to process {} (pid={}): {}, will escalate", process.id, pid, e);
            }
        }

        // 3. Poll: wait for each process until it exits or its deadline passes
        let mut to_escalate: Vec<Process> = Vec::new();
        while !entries.is_empty() {
            let now = Instant::now();
            let mut still_waiting = Vec::new();
            for (mut process, deadline) in entries.drain(..) {
                if !process.is_running() {
                    debug!("Process {} (pid={}) exited after signal", process.id, process.pid);
                    process.join_readers(Duration::from_millis(500));
                } else if now >= deadline {
                    to_escalate.push(process);
                } else {
                    still_waiting.push((process, deadline));
                }
            }
            entries = still_waiting;
            if !entries.is_empty() {
                thread::sleep(Duration::from_millis(50));
            }
        }

        // 4. Escalate to SIGKILL for processes that didn't exit in time.
        // Processes whose force_kill fails are kept for re-insertion.
        let mut errors: Vec<ProcessManagerError> = Vec::new();
        let mut to_reap: Vec<Process> = Vec::new();
        let mut to_reinsert: Vec<Process> = Vec::new();
        for mut process in to_escalate {
            warn!(
                "Process {} (pid={}) did not exit after {:?}, escalating to SIGKILL",
                process.id, process.pid, process.config.terminate_timeout
            );
            match process.force_kill() {
                Ok(()) => to_reap.push(process),
                Err(e) if e.raw_os_error() == Some(libc::ESRCH) => {
                    debug!("Process {} (pid={}) already exited before SIGKILL", process.id, process.pid);
                    process.join_readers(Duration::from_millis(500));
                    to_reap.push(process);
                }
                Err(e) => {
                    error!("Failed to force-kill process {} (pid={}): {}", process.id, process.pid, e);
                    errors.push(ProcessManagerError::SignalFailed(process.pid, e.to_string()));
                    to_reinsert.push(process);
                }
            }
        }

        // 5. Wait for SIGKILL to take effect (bounded - process may be in D state)
        for process in &mut to_reap {
            let kill_deadline = Instant::now() + Duration::from_millis(500);
            while Instant::now() < kill_deadline {
                if process.child.as_mut().is_some_and(|child| child.try_wait().ok().flatten().is_some()) {
                    break;
                }
                thread::sleep(Duration::from_millis(10));
            }
            if process.child.as_mut().is_some_and(|child| child.try_wait().ok().flatten().is_none()) {
                warn!("Process {} (pid={}) did not exit within 500ms after SIGKILL (may be in D state)", process.id, process.pid);
            }
            debug!("Process {} (pid={}) killed with SIGKILL", process.id, process.pid);
            process.join_readers(Duration::from_millis(500));
        }

        // 6. Re-insert processes that couldn't be killed so they remain tracked
        for mut process in to_reinsert {
            process.state = ProcessState::Failed;
            warn!("Re-inserting process {} (pid={}) into manager after failed kill", process.id, process.pid);
            self.processes.insert(process.id, process);
        }

        if !errors.is_empty() {
            return Err(StopManyError::new(errors).into());
        }
        Ok(())
    }

    /// Stop all processes with a given label.
    pub fn stop_label<L: Into<Label>>(&self, label: L) -> Result<(), ProcessManagerError> {
        let label = label.into();
        let ids: Vec<ProcessId> = self
            .processes
            .iter()
            .filter(|entry| entry.value().label == label)
            .map(|entry| *entry.key())
            .collect();

        self.stop_many(ids)
    }

    /// Stop all managed processes with `terminate_on_exit = true`.
    ///
    /// Called automatically on `Drop`.
    pub fn stop_terminate_on_exit(&self) {
        let ids: Vec<ProcessId> = self
            .processes
            .iter()
            .filter(|entry| entry.value().terminate_on_exit)
            .map(|entry| *entry.key())
            .collect();

        if let Err(e) = self.stop_many(ids) {
            error!("Failed to stop processes on terminate_on_exit: {}", e);
        }
    }

    /// Stop all managed processes.
    pub fn stop_all(&self) {
        let ids: Vec<ProcessId> = self.processes.iter().map(|entry| *entry.key()).collect();
        if let Err(e) = self.stop_many(ids) {
            error!("Failed to stop processes during stop_all: {}", e);
        }
    }

    /// Restart a process by ID.
    ///
    /// If the process is in `Restarting` state (backoff wait), cancels the
    /// backoff, resets restart state, and spawns immediately.
    /// If the process is running, stops it (with grace period and SIGKILL
    /// escalation), then spawns a new process in-place with the same
    /// `ProcessId`. Returns the same `ProcessId`.
    pub fn restart(&self, id: ProcessId) -> Result<ProcessId, ProcessManagerError> {
        // Externals have no spawn config - there is nothing to restart.
        if self.externals.contains_key(&id) {
            return Err(ProcessManagerError::ExternalNotRestartable(id));
        }
        // Get config and label, and handle Restarting state
        let (config, label, is_restarting) = {
            let process = self.processes.get(&id).ok_or(ProcessManagerError::NotFound(id))?;
            (Arc::clone(&process.config), process.label.clone(), process.state == ProcessState::Restarting)
        };

        if is_restarting {
            // Cancel backoff, reset restart state, spawn in-place
            debug!("Process {} is in Restarting state, cancelling backoff and spawning immediately", id);
            let mut entry = self.processes.get_mut(&id).ok_or(ProcessManagerError::NotFound(id))?;
            let process = entry.value_mut();
            // Clean up any remaining OS resources (should already be None)
            if let Some(child) = process.child.as_mut() {
                let _ = child.wait();
            }
            process.child = None;
            process.join_readers(Duration::from_millis(500));
            if let Some(restart_state) = &mut process.restart_state {
                restart_state.reset();
            }
        } else {
            // Normal restart: stop the OS process, then spawn in-place
            self.stop(id)?;

            // Re-insert a placeholder so we can spawn in-place
            // stop() removed the entry, so we need to create a new one with the same ID
        }

        // Spawn the new process
        let spawn = self.spawn_internal(id, &label, &config)?;

        // Update the entry in-place (or re-insert with same ID)
        let process = Process {
            id,
            pid: spawn.child.id(),
            program_name: config.command.clone(),
            label: label.clone(),
            terminate_on_exit: config.terminate_on_exit,
            config: Arc::clone(&config),
            child: Some(spawn.child),
            stdout_reader: spawn.stdout_reader,
            stderr_reader: spawn.stderr_reader,
            state: ProcessState::Starting,
            restart_state: if config.restart_on_exit { Some(RestartState::new()) } else { None },
            spawn_sequence: SpawnSequence::new(self.next_spawn_sequence.fetch_add(1, Ordering::Relaxed)),
            cascade_flag: false,
            resolved_deps: Vec::new(),
            waiting_since: None,
            spawned_at: Some(SpawnedAt::now()),
            cpu_sample: None,
            presentation_report: PresentationReport::default(),
            style_report: StyleReport::default(),
            surface_report: SurfaceReport::default(),
            rotation_report: RotationReport::default(),
            instances: Vec::new(),
        };

        if is_restarting {
            // Update in-place
            let mut entry = self.processes.get_mut(&id).ok_or(ProcessManagerError::NotFound(id))?;
            let existing = entry.value_mut();
            existing.pid = process.pid;
            existing.child = process.child;
            existing.stdout_reader = process.stdout_reader;
            existing.stderr_reader = process.stderr_reader;
            existing.state = ProcessState::Starting;
            existing.spawned_at = process.spawned_at;
            existing.presentation_report = process.presentation_report;
            existing.style_report = process.style_report;
            existing.surface_report = process.surface_report;
            if let Some(restart_state) = &mut existing.restart_state {
                restart_state.mark_started(Instant::now());
            }
        } else {
            // Re-insert with same ID (stop() removed it)
            self.processes.insert(id, process);
            // Mark started for restart tracking
            if let Some(mut entry) = self.processes.get_mut(&id)
                && let Some(restart_state) = &mut entry.restart_state
            {
                restart_state.mark_started(Instant::now());
            }
        }

        debug!("Restarted process '{}' (id={}, label='{}')", config.command, id, label);
        Ok(id)
    }

    /// Restart all processes with a given label.
    ///
    /// Restarts each matching process in-place, preserving `ProcessId`s.
    /// Returns the `ProcessId`s of the restarted processes (same IDs).
    pub fn restart_label<L: Into<Label>>(&self, label: L) -> Result<Vec<ProcessId>, ProcessManagerError> {
        let label = label.into();
        let ids: Vec<ProcessId> = self
            .processes
            .iter()
            .filter(|entry| entry.value().label == label)
            .map(|entry| *entry.key())
            .collect();

        if ids.is_empty() {
            return Ok(Vec::new());
        }

        let mut new_ids = Vec::with_capacity(ids.len());
        for id in ids {
            new_ids.push(self.restart(id)?);
        }
        Ok(new_ids)
    }

    /// Start a process and wait for all dependencies to be `Running`.
    ///
    /// If `depends_on` is non-empty, this blocks until all dependencies
    /// are `Running` or `dependency_timeout` elapses. Returns
    /// `ProcessManagerError::DependencyTimeout` if a dependency is not
    /// ready in time.
    ///
    /// For non-blocking start, use `start()` which inserts a `Waiting`
    /// placeholder and spawns the process asynchronously once
    /// dependencies are ready.
    pub fn start_with_deps<L: Into<Label>>(&self, label: L, config: &ProcessConfig) -> Result<ProcessId, ProcessManagerError> {
        let id = self.start(label, config)?;

        // If the process is already Running (no deps or deps were ready),
        // return immediately.
        #[allow(clippy::collapsible_if)]
        if let Some(entry) = self.processes.get(&id) {
            if entry.state != ProcessState::Waiting {
                return Ok(id);
            }
        }

        // Block until deps are Running or timeout
        let timeout = config.dependency_timeout;
        let deadline = Instant::now() + timeout;
        loop {
            if Instant::now() >= deadline {
                // Timeout - fail the process
                if let Some(mut entry) = self.processes.get_mut(&id) {
                    entry.state = ProcessState::Failed;
                }
                let dep = config.depends_on.first().cloned();
                return Err(ProcessManagerError::DependencyTimeout { id, dependency: dep });
            }

            // Check if the process has transitioned out of Waiting
            if let Some(entry) = self.processes.get(&id) {
                match entry.state {
                    ProcessState::Starting | ProcessState::Running => return Ok(id),
                    ProcessState::Failed => {
                        let dep = config.depends_on.first().cloned();
                        return Err(ProcessManagerError::DependencyTimeout { id, dependency: dep });
                    }
                    ProcessState::Waiting => {}
                    _ => return Ok(id),
                }
            } else {
                // Process was removed
                return Err(ProcessManagerError::NotFound(id));
            }

            thread::sleep(Duration::from_millis(50));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use process_manager_model::KillSignal;
    use process_manager_model::StdioConfig;

    #[test]
    fn test_process_manager_stop_all() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("sleep".to_string())
            .args(vec!["10".to_string()])
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let _ = manager.start("a", &config).unwrap();
        let _ = manager.start("b", &config).unwrap();
        let _ = manager.start("c", &config).unwrap();
        assert_eq!(manager.len(), 3);
        manager.stop_all();
        assert!(manager.is_empty());
    }

    #[test]
    fn test_process_manager_stop_nonexistent() {
        let manager = ProcessManager::new();
        let result = manager.stop(ProcessId::new(999));
        assert!(matches!(result, Err(ProcessManagerError::NotFound(_))));
    }

    #[test]
    fn test_process_manager_stop_label() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("sleep".to_string())
            .args(vec!["10".to_string()])
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let _ = manager.start("group", &config).unwrap();
        let _ = manager.start("group", &config).unwrap();
        let _ = manager.start("other", &config).unwrap();
        assert_eq!(manager.len(), 3);
        manager.stop_label("group").unwrap();
        assert_eq!(manager.len(), 1);
        manager.stop_all();
    }

    #[test]
    fn test_process_terminate_sigterm() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("sleep".to_string())
            .args(vec!["10".to_string()])
            .kill_signal(KillSignal::Sigterm)
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let id = manager.start("test", &config).unwrap();
        manager.stop(id).unwrap();
        assert!(manager.is_empty());
    }

    #[test]
    fn test_process_terminate_sigkill() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("sleep".to_string())
            .args(vec!["10".to_string()])
            .kill_signal(KillSignal::Sigkill)
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let id = manager.start("test", &config).unwrap();
        manager.stop(id).unwrap();
        assert!(manager.is_empty());
    }

    #[test]
    fn test_process_terminate_escalation() {
        let manager = ProcessManager::new();
        // Use a shell command that traps SIGTERM so SIGTERM is ignored,
        // forcing escalation to SIGKILL after the grace period.
        let config = ProcessConfig::builder()
            .command("trap '' TERM; sleep 100".to_string())
            .shell(true)
            .kill_signal(KillSignal::Sigterm)
            .terminate_timeout(Duration::from_millis(200))
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let id = manager.start("test", &config).unwrap();
        // Give the trap time to be installed
        thread::sleep(Duration::from_millis(100));
        // stop should escalate to SIGKILL after 200ms
        let start = Instant::now();
        manager.stop(id).unwrap();
        let elapsed = start.elapsed();
        assert!(
            elapsed >= Duration::from_millis(150),
            "Should have waited at least the timeout before escalating: {:?}",
            elapsed
        );
        assert!(manager.is_empty());
    }

    #[test]
    fn test_process_terminate_on_exit_drop() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("sleep".to_string())
            .args(vec!["10".to_string()])
            .terminate_on_exit(true)
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let _ = manager.start("test", &config).unwrap();
        assert_eq!(manager.len(), 1);
        // Drop the manager - should terminate the process
        drop(manager);
        // If the process wasn't terminated, it would linger as a zombie
        // but we can't easily verify from here. The test passes if no panic.
    }

    #[test]
    fn test_reaper_detects_exit() {
        let (sender, receiver) = std::sync::mpsc::channel::<ProcessExitEvent>();
        let manager = ProcessManager::with_reaper(Duration::from_millis(100), sender).unwrap();
        let config = ProcessConfig::builder()
            .command("true".to_string())
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let _ = manager.start("test", &config).unwrap();
        // Wait for the reaper to detect the exit
        let event = receiver.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(event.label, "test");
        assert!(!event.restart_on_exit);
        assert!(event.exit_status.is_some());
        assert!(event.exit_status.unwrap().success());
    }

    #[test]
    fn test_reaper_restart_on_exit() {
        let (sender, receiver) = std::sync::mpsc::channel::<ProcessExitEvent>();
        let manager = ProcessManager::with_reaper(Duration::from_millis(100), sender).unwrap();
        let config = ProcessConfig::builder()
            .command("true".to_string())
            .restart_on_exit(true)
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let _ = manager.start("test", &config).unwrap();
        let event = receiver.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(event.restart_on_exit);
    }

    #[test]
    fn test_reaper_exit_status_nonzero() {
        let (sender, receiver) = std::sync::mpsc::channel::<ProcessExitEvent>();
        let manager = ProcessManager::with_reaper(Duration::from_millis(100), sender).unwrap();
        let config = ProcessConfig::builder()
            .command("false".to_string())
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let _ = manager.start("test", &config).unwrap();
        let event = receiver.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(event.label, "test");
        assert!(event.exit_status.is_some());
        assert!(!event.exit_status.unwrap().success());
    }

    #[test]
    fn test_process_forked_stop_label() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("sleep".to_string())
            .args(vec!["10".to_string()])
            .forked(true)
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let _ = manager.start("forked-label", &config).unwrap();
        assert_eq!(manager.len(), 1);
        manager.stop_label("forked-label").unwrap();
        assert!(manager.is_empty());
    }

    #[test]
    fn test_process_forked_reaper_detects_exit() {
        let (sender, receiver) = std::sync::mpsc::channel::<ProcessExitEvent>();
        let manager = ProcessManager::with_reaper(Duration::from_millis(100), sender).unwrap();
        let config = ProcessConfig::builder()
            .command("true".to_string())
            .forked(true)
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let _ = manager.start("test", &config).unwrap();
        let event = receiver.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(event.label, "test");
    }

    #[test]
    fn test_restart_single_process() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("sleep".to_string())
            .args(vec!["10".to_string()])
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let id = manager.start("test", &config).unwrap();
        assert_eq!(manager.len(), 1);
        let new_id = manager.restart(id).unwrap();
        assert_eq!(manager.len(), 1);
        assert_eq!(id, new_id);
        assert!(manager.get_info(new_id).is_some());
        manager.stop(new_id).unwrap();
    }

    #[test]
    fn test_restart_nonexistent() {
        let manager = ProcessManager::new();
        let result = manager.restart(ProcessId::new(999));
        assert!(matches!(result, Err(ProcessManagerError::NotFound(_))));
    }

    #[test]
    fn test_restart_label() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("sleep".to_string())
            .args(vec!["10".to_string()])
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let _ = manager.start("group", &config).unwrap();
        let _ = manager.start("group", &config).unwrap();
        let _ = manager.start("other", &config).unwrap();
        assert_eq!(manager.len(), 3);

        let new_ids = manager.restart_label("group").unwrap();
        assert_eq!(new_ids.len(), 2);
        assert_eq!(manager.len(), 3);
        assert_eq!(manager.pids_by_label("group").len(), 2);
        assert_eq!(manager.pids_by_label("other").len(), 1);
        manager.stop_all();
    }

    #[test]
    fn test_restart_label_nonexistent() {
        let manager = ProcessManager::new();
        let result = manager.restart_label("nonexistent");
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[test]
    fn test_reaper_exit_event_state_stopped() {
        let (sender, receiver) = std::sync::mpsc::channel::<ProcessExitEvent>();
        let manager = ProcessManager::with_reaper(Duration::from_millis(100), sender).unwrap();
        let config = ProcessConfig::builder()
            .command("true".to_string())
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let _ = manager.start("test", &config).unwrap();
        let event = receiver.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(event.state, ProcessState::Stopped);
    }

    #[test]
    fn test_reaper_exit_event_state_crashed() {
        let (sender, receiver) = std::sync::mpsc::channel::<ProcessExitEvent>();
        let manager = ProcessManager::with_reaper(Duration::from_millis(100), sender).unwrap();
        let config = ProcessConfig::builder()
            .command("false".to_string())
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let _ = manager.start("test", &config).unwrap();
        let event = receiver.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(event.state, ProcessState::Crashed);
    }
}
