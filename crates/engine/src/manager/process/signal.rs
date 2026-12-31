//! Signal delivery - `send_signal` per id and the label-wide
//! `send_signal_label` fan-out.

use super::ProcessManager;
use crate::manager::ProcessManagerError;
use crate::manager::StopManyError;
use process_manager_model::Label;
use process_manager_model::ProcessId;
use process_manager_model::ProcessState;
use process_manager_model::Signal;
use tracing::debug;

impl ProcessManager {
    /// Send a signal to a specific process by ID.
    ///
    /// The process remains in the manager - this does not stop or remove it.
    /// Use [`stop`](Self::stop) for termination with grace period and escalation.
    pub fn send_signal(&self, id: ProcessId, signal: process_manager_model::Signal) -> Result<(), ProcessManagerError> {
        if let Some(process) = self.externals.get(&id) {
            let pid = process.pid;
            drop(process);
            let nix_signal = signal.to_nix_signal();
            nix::sys::signal::kill(nix::unistd::Pid::from_raw(pid as i32), nix_signal).map_err(|e| ProcessManagerError::SignalFailed(pid, e.to_string()))?;
            debug!("Sent signal {:?} to external process {} (pid={})", signal, id, pid);
            return Ok(());
        }
        let process = self.processes.get_mut(&id).ok_or(ProcessManagerError::NotFound(id))?;
        if process.state == ProcessState::Restarting {
            return Err(ProcessManagerError::ProcessInRestartingState(id));
        }
        let nix_signal = signal.to_nix_signal();
        nix::sys::signal::kill(nix::unistd::Pid::from_raw(process.pid as i32), nix_signal)
            .map_err(|e| ProcessManagerError::SignalFailed(process.pid, e.to_string()))?;
        debug!("Sent signal {:?} to process {} (pid={})", signal, process.id, process.pid);
        Ok(())
    }

    /// Send a signal to all processes with a given label.
    ///
    /// Processes remain in the manager. Returns an error if any signal delivery
    /// fails, but still attempts all processes.
    pub fn send_signal_label<L: Into<Label>>(&self, label: L, signal: Signal) -> Result<(), StopManyError> {
        let label = label.into();
        let ids: Vec<ProcessId> = self
            .processes
            .iter()
            .filter(|entry| entry.value().label == label)
            .map(|entry| *entry.key())
            .collect();

        if ids.is_empty() {
            return Ok(());
        }

        let mut errors: Vec<ProcessManagerError> = Vec::new();
        for id in ids {
            if let Err(e) = self.send_signal(id, signal) {
                errors.push(e);
            }
        }

        if !errors.is_empty() {
            return Err(StopManyError::new(errors));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use process_manager_model::ProcessConfig;
    use process_manager_model::StdioConfig;
    use std::time::Duration;

    #[test]
    fn test_send_signal_to_running_process() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("sleep".to_string())
            .args(vec!["30".to_string()])
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let id = manager.start("signal-test", &config).unwrap();
        assert_eq!(manager.is_running(id), Some(true));

        // SIGTERM should cause sleep to exit
        manager.send_signal(id, process_manager_model::Signal::Sigterm).unwrap();

        // Give it time to exit
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(manager.is_running(id), Some(false));

        manager.stop(id).unwrap();
    }

    #[test]
    fn test_send_signal_nonexistent() {
        let manager = ProcessManager::new();
        let result = manager.send_signal(ProcessId::new(999), process_manager_model::Signal::Sigusr1);
        assert!(matches!(result, Err(ProcessManagerError::NotFound(_))));
    }

    #[test]
    fn test_send_signal_label() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("sleep".to_string())
            .args(vec!["30".to_string()])
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();

        let id1 = manager.start("group", &config).unwrap();
        let id2 = manager.start("group", &config).unwrap();
        let _ = manager.start("other", &config).unwrap();

        assert_eq!(manager.len(), 3);

        // Send SIGTERM to all "group" processes
        manager.send_signal_label("group", process_manager_model::Signal::Sigterm).unwrap();

        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(manager.is_running(id1), Some(false));
        assert_eq!(manager.is_running(id2), Some(false));
        // "other" should still be running
        assert_eq!(manager.pids_by_label("other").len(), 1);

        manager.stop_all();
    }

    #[test]
    fn test_send_signal_label_nonexistent() {
        let manager = ProcessManager::new();
        let result = manager.send_signal_label("nonexistent", process_manager_model::Signal::Sigusr1);
        assert!(result.is_ok());
    }

    #[test]
    fn test_send_signal_sigwinch_does_not_terminate() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("sleep".to_string())
            .args(vec!["30".to_string()])
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let id = manager.start("winch-test", &config).unwrap();

        // SIGWINCH is ignored by default, process should keep running
        manager.send_signal(id, process_manager_model::Signal::Sigwinch).unwrap();
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(manager.is_running(id), Some(true));

        manager.stop(id).unwrap();
    }
}
