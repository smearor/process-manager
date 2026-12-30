use crate::process::RestartState;
use crate::process::procfs::ProcStats;
use nix::sys::signal::Signal;
use nix::unistd::Pid;
use process_manager_model::KillSignal;
use process_manager_model::Label;
use process_manager_model::ProcessConfig;
use process_manager_model::ProcessId;
use process_manager_model::ProcessInfo;
use process_manager_model::ProcessMetrics;
use process_manager_model::ProcessState;
use process_manager_model::SpawnSequence;
use process_manager_model::SpawnedAt;
use smearor_presentation_model::PresentationReport;
use smearor_rotation_model::RotationReport;
use smearor_theme_model::StyleReport;
use smearor_translucency_model::SurfaceReport;
use std::process::Child;
use std::process::ExitStatus;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Instant;

/// A managed child process.
///
/// Represents a running or completed child process tracked by `ProcessManager`.
/// The `child` handle is always `Some` - even forked processes (with `setsid()`)
/// are tracked with their `Child` handle for stop/reaper operations.
#[derive(Debug)]
#[must_use]
pub struct Process {
    /// Unique identifier assigned by the `ProcessManager`.
    pub id: ProcessId,

    /// The PID of the child process.
    pub pid: u32,

    /// The program name (for error reporting).
    pub program_name: String,

    /// The label under which this process was started (for grouped operations).
    pub label: Label,

    /// Whether to terminate this process when the `ProcessManager` is dropped.
    pub terminate_on_exit: bool,

    /// The configuration this process was started with.
    pub config: Arc<ProcessConfig>,

    /// Live mirror of `io.smearor.Rotation1`'s read-only
    /// `SupportedProperties` - filled by `ReportRotation` and
    /// `PropertiesChanged` routing through `apply_rotation_report`.
    pub rotation_report: RotationReport,

    /// Live mirror of `io.smearor.Presentation1`'s read-only
    /// properties (`IsLayer`/`Namespace`) - filled by
    /// `ReportPresentation` and `PropertiesChanged` routing through
    /// `apply_presentation_report`.
    pub presentation_report: PresentationReport,

    /// Live mirror of `io.smearor.Style1`'s read-only
    /// `KnownColorNames` - filled by `ReportStyle` and
    /// `PropertiesChanged` routing through `apply_style_report`.
    pub style_report: StyleReport,

    /// Live mirror of `io.smearor.Surface1`'s read-only
    /// `ClickThroughRegion` - filled by `ReportSurface` and
    /// `PropertiesChanged` routing through `apply_surface_report`.
    pub surface_report: SurfaceReport,

    /// The child process handle. Always `Some` - forked processes are also
    /// tracked (with `setsid()` applied via `pre_exec`).
    pub child: Option<Child>,

    /// Join handle for the stdout reader thread, if stdout was piped.
    pub stdout_reader: Option<JoinHandle<()>>,

    /// Join handle for the stderr reader thread, if stderr was piped.
    pub stderr_reader: Option<JoinHandle<()>>,

    /// The current lifecycle state of this process.
    ///
    /// Updated lazily by `state()` / `is_running()` via non-blocking
    /// `try_wait()`, and explicitly by `stop()` / `restart()`.
    pub state: ProcessState,

    /// Restart tracking state for automatic restarts with backoff.
    ///
    /// `Some` when `restart_on_exit` is `true`, `None` otherwise.
    /// Maintained by the reaper thread.
    pub restart_state: Option<RestartState>,

    /// Monotonically increasing sequence number assigned at `start()` time.
    ///
    /// Used by `RestForOne` strategy to determine which processes were
    /// started after the crashed one. Unlike `Instant` timestamps, this is
    /// a deterministic integer that is immune to clock resolution issues
    /// with near-simultaneous spawns and remains stable across manual
    /// partial restarts.
    ///
    /// The sequence is global across all processes (not per-group), so
    /// `RestForOne` compares sequence numbers within the same label group.
    /// Assigned from `ProcessManager::next_spawn_sequence` atomic counter.
    pub spawn_sequence: SpawnSequence,

    /// Whether this process is being stopped as part of a supervisor cascade.
    ///
    /// Set to `true` by the reaper before sending kill signals to processes
    /// affected by `OneForAll` or `RestForOne`. When the reaper detects the
    /// exit of a process with this flag set, it emits a `ProcessExitEvent`
    /// with `state: Stopped` but does **not** trigger the supervisor strategy
    /// again - the cascade is already being handled by the originating crash.
    ///
    /// This prevents recursive cascade loops: without this flag, stopping
    /// process B (as part of A's `OneForAll`) would generate an exit event
    /// for B, which would trigger `OneForAll` again, stopping A and C, and
    /// so on.
    ///
    /// Reset to `false` when the process is restarted.
    pub cascade_flag: bool,

    /// Resolved dependency `ProcessId`s, bound at `start()` time.
    ///
    /// When `depends_on` contains `DependencyRef::Label("foo")`, the label
    /// is resolved to a concrete `ProcessId` at `start()` time and stored
    /// here. The reaper checks these `ProcessId`s (not the original labels)
    /// to determine whether dependencies are `Running` or have entered a
    /// terminal state.
    ///
    /// This binding ensures that if a new process is later started with the
    /// same label, it does not accidentally satisfy an existing dependency.
    /// `DependencyRef::Id` entries are stored as-is.
    ///
    /// Empty for processes without `depends_on`.
    pub resolved_deps: Vec<ProcessId>,

    /// Timestamp when the process entered `Waiting` state, if any.
    ///
    /// Set when a process is inserted in `Waiting` state because its
    /// dependencies are not yet `Running`. Used by the reaper to enforce
    /// `dependency_timeout` - if the process has been `Waiting` longer
    /// than the timeout, it transitions to `Failed`.
    ///
    /// `None` for processes that were never in `Waiting` state, or after
    /// the process transitions out of `Waiting`.
    pub waiting_since: Option<Instant>,

    /// Wall-clock time the current incarnation was spawned; refreshed
    /// on every restart. `None` while the process waits on
    /// dependencies - nothing has spawned yet.
    pub spawned_at: Option<SpawnedAt>,

    /// CPU sampling state for [`Process::sample_metrics`] - the
    /// previous `/proc` reading (jiffies + timestamp) the next sample
    /// deltas against. `None` before the first sample and reset when
    /// the pid stops answering (respawn starts a clean window).
    pub cpu_sample: Option<(u64, Instant)>,
}

impl Process {
    /// The current lifecycle state of this process.
    ///
    /// Performs a non-blocking `try_wait()` to detect whether the process has
    /// exited since the last check. If it has, the state is updated to
    /// `Stopped` (success) or `Crashed` (failure) and returned.
    ///
    /// For processes in `Stopping`, `Stopped`, `Crashed`, `Restarting`, or
    /// `Failed`, the state is returned as-is without polling.
    pub fn state(&mut self) -> ProcessState {
        if self.state.is_terminated() || self.state == ProcessState::Stopping || self.state == ProcessState::Restarting || self.state == ProcessState::Waiting {
            return self.state;
        }
        match &mut self.child {
            Some(child) => match child.try_wait() {
                Ok(Some(status)) => {
                    self.state = if status.success() { ProcessState::Stopped } else { ProcessState::Crashed };
                    self.state
                }
                Ok(None) => {
                    self.state = ProcessState::Running;
                    ProcessState::Running
                }
                Err(_) => {
                    self.state = ProcessState::Crashed;
                    ProcessState::Crashed
                }
            },
            None => {
                self.state = ProcessState::Stopped;
                ProcessState::Stopped
            }
        }
    }

    /// Whether the child process is still running.
    ///
    /// Delegates to `state()` and returns `true` if the state is `Running`.
    /// Uses non-blocking `try_wait()` on the `Child` handle for all processes
    /// (forked and non-forked). No `/proc` polling needed since the `Child`
    /// handle is always available.
    pub fn is_running(&mut self) -> bool {
        self.state().is_alive()
    }

    /// Non-blocking check whether the child has exited.
    ///
    /// Returns `Some(ExitStatus)` if the process has exited, `None` if it is
    /// still running or the status could not be determined.
    pub fn try_wait_exit(&mut self) -> Option<ExitStatus> {
        match &mut self.child {
            Some(child) => child.try_wait().ok().flatten(),
            None => None,
        }
    }

    /// Wait for the child process to exit. Returns the exit status.
    ///
    /// Blocks until the child process exits. Only available for non-forked
    /// processes (forked processes should use `is_running()` with the reaper).
    pub fn wait(&mut self) -> std::io::Result<ExitStatus> {
        match &mut self.child {
            Some(child) => child.wait(),
            None => Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "No child handle")),
        }
    }

    /// Send the configured kill signal to the child process.
    ///
    /// Uses `nix::sys::signal::kill(Pid::from_raw(pid), signal)` for both
    /// forked and tracked processes, since `std::process::Child::kill()`
    /// always sends `SIGKILL` and does not respect `kill_signal`.
    ///
    /// Returns `ESRCH` if `pid` is 0 (Waiting/Failed process with no OS child),
    /// since `kill(0, signal)` would broadcast to the entire process group.
    pub fn send_signal(&mut self, signal: KillSignal) -> std::io::Result<()> {
        if self.pid == 0 {
            return Err(std::io::Error::from_raw_os_error(libc::ESRCH));
        }
        let nix_signal = signal.to_nix_signal();
        nix::sys::signal::kill(Pid::from_raw(self.pid as i32), nix_signal).map_err(|e| std::io::Error::from_raw_os_error(e as i32))
    }

    /// Force-kill the child process with `SIGKILL`.
    ///
    /// This is the escalation step after `SIGTERM` + grace period.
    /// Uses `nix::sys::signal::kill(Pid::from_raw(pid), Signal::SIGKILL)`.
    ///
    /// Returns `ESRCH` if `pid` is 0 (Waiting/Failed process with no OS child).
    pub fn force_kill(&mut self) -> std::io::Result<()> {
        if self.pid == 0 {
            return Err(std::io::Error::from_raw_os_error(libc::ESRCH));
        }
        nix::sys::signal::kill(Pid::from_raw(self.pid as i32), Signal::SIGKILL).map_err(|e| std::io::Error::from_raw_os_error(e as i32))
    }

    /// Join reader threads with a timeout.
    ///
    /// After the child process exits, its stdout/stderr pipes are closed
    /// and the reader threads should terminate. This joins them with a
    /// short timeout to avoid lingering threads. Threads that don't finish
    /// within the timeout are detached (logged as warning).
    pub fn join_readers(&mut self, timeout: std::time::Duration) {
        for (name, handle) in [("stdout", self.stdout_reader.take()), ("stderr", self.stderr_reader.take())] {
            if let Some(handle) = handle {
                let start = std::time::Instant::now();
                while !handle.is_finished() && start.elapsed() < timeout {
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
                if handle.is_finished() {
                    let _ = handle.join();
                } else {
                    tracing::warn!("Process {} (pid={}) {} reader thread did not finish within {:?}, detaching", self.id, self.pid, name, timeout);
                }
            }
        }
    }

    /// Samples `/proc/<pid>` utilization; `cpu_percent` is the delta
    /// to the previous call's reading (top-style percent of one core,
    /// so multithreaded processes can exceed 100) and `rss_bytes` the
    /// current resident set size. Returns `ProcessMetrics::default()`
    /// (`None`s) when `/proc` is unreadable - dead or unsampled
    /// process - and resets the delta window so a respawn starts
    /// clean.
    pub fn sample_metrics(&mut self) -> ProcessMetrics {
        match ProcStats::read(self.pid) {
            Some(stats) => {
                let now = Instant::now();
                let cpu_percent = self.cpu_sample.and_then(|(jiffies, sampled_at)| {
                    let cpu_seconds = stats.cpu_jiffies.checked_sub(jiffies)? as f64 / ProcStats::ticks_per_second();
                    let wall_seconds = now.duration_since(sampled_at).as_secs_f64();
                    (wall_seconds > 0.0).then_some(100.0 * cpu_seconds / wall_seconds)
                });
                self.cpu_sample = Some((stats.cpu_jiffies, now));
                ProcessMetrics {
                    cpu_percent,
                    rss_bytes: Some(stats.rss_bytes),
                }
            }
            None => {
                self.cpu_sample = None;
                ProcessMetrics::default()
            }
        }
    }
}

impl From<&Process> for ProcessInfo {
    fn from(process: &Process) -> Self {
        Self {
            id: process.id,
            pid: process.pid,
            program_name: process.program_name.clone(),
            label: process.label.clone(),
            terminate_on_exit: process.terminate_on_exit,
            config: Arc::clone(&process.config),
            rotation: process.config.rotation.as_ref().and_then(|rotation| rotation.rotation),
            state: process.state,
            spawn_sequence: process.spawn_sequence,
            spawned_at: process.spawned_at,
            restart_count: process.restart_state.as_ref().map(RestartState::restart_count).unwrap_or(0),
            capabilities: Vec::new(),
            rotation_report: process.rotation_report.clone(),
            presentation_report: process.presentation_report.clone(),
            style_report: process.style_report.clone(),
            surface_report: process.surface_report.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    #[test]
    fn test_process_is_running_true() {
        let child = Command::new("sleep").arg("10").spawn().unwrap();
        let pid = child.id();
        let mut process = Process {
            id: ProcessId::new(1),
            pid,
            program_name: "sleep".to_string(),
            label: Label::new("test"),
            terminate_on_exit: false,
            config: Arc::new(ProcessConfig::builder().command("sleep".to_string()).build()),
            child: Some(child),
            stdout_reader: None,
            stderr_reader: None,
            state: ProcessState::Starting,
            restart_state: None,
            spawn_sequence: SpawnSequence::new(0),
            cascade_flag: false,
            resolved_deps: Vec::new(),
            waiting_since: None,
            rotation_report: RotationReport::default(),
            presentation_report: PresentationReport::default(),
            style_report: StyleReport::default(),
            surface_report: SurfaceReport::default(),
            spawned_at: Some(SpawnedAt::now()),
            cpu_sample: None,
        };
        assert!(process.is_running());
        assert_eq!(process.state, ProcessState::Running);
        // Clean up
        let _ = process.send_signal(KillSignal::Sigkill);
        let _ = process.child.as_mut().unwrap().wait();
    }

    #[test]
    fn test_process_is_running_false_after_exit() {
        let mut child = Command::new("true").spawn().unwrap();
        let pid = child.id();
        // Wait for it to exit
        let _ = child.wait();
        let mut process = Process {
            id: ProcessId::new(1),
            pid,
            program_name: "true".to_string(),
            label: Label::new("test"),
            terminate_on_exit: false,
            config: Arc::new(ProcessConfig::builder().command("true".to_string()).build()),
            child: Some(child),
            stdout_reader: None,
            stderr_reader: None,
            state: ProcessState::Starting,
            restart_state: None,
            spawn_sequence: SpawnSequence::new(0),
            cascade_flag: false,
            resolved_deps: Vec::new(),
            waiting_since: None,
            rotation_report: RotationReport::default(),
            presentation_report: PresentationReport::default(),
            style_report: StyleReport::default(),
            surface_report: SurfaceReport::default(),
            spawned_at: Some(SpawnedAt::now()),
            cpu_sample: None,
        };
        assert!(!process.is_running());
        assert_eq!(process.state, ProcessState::Stopped);
    }

    #[test]
    fn test_process_state_crashed_after_failure() {
        let mut child = Command::new("false").spawn().unwrap();
        let pid = child.id();
        let _ = child.wait();
        let mut process = Process {
            id: ProcessId::new(1),
            pid,
            program_name: "false".to_string(),
            label: Label::new("test"),
            terminate_on_exit: false,
            config: Arc::new(ProcessConfig::builder().command("false".to_string()).build()),
            child: Some(child),
            stdout_reader: None,
            stderr_reader: None,
            state: ProcessState::Starting,
            restart_state: None,
            spawn_sequence: SpawnSequence::new(0),
            cascade_flag: false,
            resolved_deps: Vec::new(),
            waiting_since: None,
            rotation_report: RotationReport::default(),
            presentation_report: PresentationReport::default(),
            style_report: StyleReport::default(),
            surface_report: SurfaceReport::default(),
            spawned_at: Some(SpawnedAt::now()),
            cpu_sample: None,
        };
        let state = process.state();
        assert_eq!(state, ProcessState::Crashed);
        assert!(!process.is_running());
    }

    #[test]
    fn test_process_send_signal_sigterm() {
        let child = Command::new("sleep").arg("10").spawn().unwrap();
        let pid = child.id();
        let mut process = Process {
            id: ProcessId::new(1),
            pid,
            program_name: "sleep".to_string(),
            label: Label::new("test"),
            terminate_on_exit: false,
            config: Arc::new(ProcessConfig::builder().command("sleep".to_string()).build()),
            child: Some(child),
            stdout_reader: None,
            stderr_reader: None,
            state: ProcessState::Starting,
            restart_state: None,
            spawn_sequence: SpawnSequence::new(0),
            cascade_flag: false,
            resolved_deps: Vec::new(),
            waiting_since: None,
            rotation_report: RotationReport::default(),
            presentation_report: PresentationReport::default(),
            style_report: StyleReport::default(),
            surface_report: SurfaceReport::default(),
            spawned_at: Some(SpawnedAt::now()),
            cpu_sample: None,
        };
        let result = process.send_signal(KillSignal::Sigterm);
        assert!(result.is_ok());
        let _ = process.child.as_mut().unwrap().wait();
    }

    #[test]
    fn test_process_force_kill() {
        let child = Command::new("sleep").arg("10").spawn().unwrap();
        let pid = child.id();
        let mut process = Process {
            id: ProcessId::new(1),
            pid,
            program_name: "sleep".to_string(),
            label: Label::new("test"),
            terminate_on_exit: false,
            config: Arc::new(ProcessConfig::builder().command("sleep".to_string()).build()),
            child: Some(child),
            stdout_reader: None,
            stderr_reader: None,
            state: ProcessState::Starting,
            restart_state: None,
            spawn_sequence: SpawnSequence::new(0),
            cascade_flag: false,
            resolved_deps: Vec::new(),
            waiting_since: None,
            rotation_report: RotationReport::default(),
            presentation_report: PresentationReport::default(),
            style_report: StyleReport::default(),
            surface_report: SurfaceReport::default(),
            spawned_at: Some(SpawnedAt::now()),
            cpu_sample: None,
        };
        let result = process.force_kill();
        assert!(result.is_ok());
        let _ = process.child.as_mut().unwrap().wait();
    }
}
