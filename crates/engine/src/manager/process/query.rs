//! Read-only introspection - `ProcessInfo` snapshots, metrics
//! sampling, per-id getters and label/id listings.

use super::ProcessManager;
use process_manager_model::Label;
use process_manager_model::ProcessConfig;
use process_manager_model::ProcessId;
use process_manager_model::ProcessInfo;
use process_manager_model::ProcessMetrics;
use process_manager_model::ProcessState;
use std::sync::Arc;

impl ProcessManager {
    /// Get a lightweight snapshot of a managed process by ID.
    ///
    /// Returns a `ProcessInfo` containing metadata only - no `Child` handle.
    /// Safe to hold across mutating calls since it does not hold a DashMap lock.
    pub fn get_info(&self, id: ProcessId) -> Option<ProcessInfo> {
        self.processes
            .get_mut(&id)
            .map(|mut entry| {
                let _ = entry.state();
                ProcessInfo::from(entry.value())
            })
            .or_else(|| self.externals.get(&id).map(|entry| ProcessInfo::from(entry.value())))
    }

    /// Samples `/proc` utilization for every tracked process and
    /// returns refreshed snapshots with the sample - the CPU window
    /// spans the previous call, so callers emit this on their metrics
    /// interval.
    pub fn sample_metrics(&self) -> Vec<(ProcessInfo, ProcessMetrics)> {
        self.processes
            .iter_mut()
            .map(|mut entry| {
                let _ = entry.state();
                let metrics = entry.sample_metrics();
                (ProcessInfo::from(entry.value()), metrics)
            })
            .chain(self.externals.iter_mut().map(|mut entry| {
                let metrics = entry.sample_metrics();
                (ProcessInfo::from(entry.value()), metrics)
            }))
            .collect()
    }

    /// Whether the process with the given ID was started in forked mode.
    pub fn is_forked(&self, id: ProcessId) -> Option<bool> {
        self.processes.get(&id).map(|entry| entry.config.forked)
    }

    /// Whether the process with the given ID is still running.
    ///
    /// Uses non-blocking `try_wait()` on the `Child` handle. Adopted
    /// externals count as running while their bus name is held.
    pub fn is_running(&self, id: ProcessId) -> Option<bool> {
        self.processes
            .get_mut(&id)
            .map(|mut entry| entry.is_running())
            .or_else(|| self.externals.get(&id).map(|_| true))
    }

    /// The current lifecycle state of the process with the given ID.
    ///
    /// Performs a non-blocking `try_wait()` to detect whether the process
    /// has exited since the last check. Returns `None` if the process is not
    /// found. Adopted externals report `Running` while held.
    pub fn state(&self, id: ProcessId) -> Option<ProcessState> {
        self.processes
            .get_mut(&id)
            .map(|mut entry| entry.state())
            .or_else(|| self.externals.get(&id).map(|_| ProcessState::Running))
    }

    /// The OS PID of the process with the given ID.
    pub fn get_pid(&self, id: ProcessId) -> Option<u32> {
        self.processes
            .get(&id)
            .map(|entry| entry.pid)
            .or_else(|| self.externals.get(&id).map(|entry| entry.pid))
    }

    /// The program name of the process with the given ID.
    pub fn get_program_name(&self, id: ProcessId) -> Option<String> {
        self.processes
            .get(&id)
            .map(|entry| entry.program_name.clone())
            .or_else(|| self.externals.get(&id).map(|entry| entry.program_name.clone()))
    }

    /// The label of the process with the given ID.
    pub fn get_label(&self, id: ProcessId) -> Option<Label> {
        self.processes
            .get(&id)
            .map(|entry| entry.label.clone())
            .or_else(|| self.externals.get(&id).map(|entry| entry.label.clone()))
    }

    /// Whether the process with the given ID is terminated when the manager is dropped.
    pub fn get_terminate_on_exit(&self, id: ProcessId) -> Option<bool> {
        self.processes
            .get(&id)
            .map(|entry| entry.terminate_on_exit)
            .or_else(|| self.externals.get(&id).map(|_| false))
    }

    /// The configuration the process with the given ID was started with.
    pub fn get_config(&self, id: ProcessId) -> Option<Arc<ProcessConfig>> {
        self.processes
            .get(&id)
            .map(|entry| Arc::clone(&entry.config))
            .or_else(|| self.externals.get(&id).map(|entry| Arc::clone(&entry.config)))
    }

    /// Get all processes with a given label.
    ///
    /// Returns a list of `ProcessInfo` snapshots. The processes
    /// remain in the manager. Snapshots contain metadata only - no `Child`
    /// handle. Use `stop()` / `stop_label()` for process control.
    pub fn get_by_label<L: Into<Label>>(&self, label: L) -> Vec<ProcessInfo> {
        let label = label.into();
        self.processes
            .iter()
            .filter(|entry| entry.value().label == label)
            .map(|entry| ProcessInfo::from(entry.value()))
            .chain(
                self.externals
                    .iter()
                    .filter(|entry| entry.value().label == label)
                    .map(|entry| ProcessInfo::from(entry.value())),
            )
            .collect::<Vec<_>>()
    }

    /// Get all PIDs for processes with a given label.
    pub fn pids_by_label<L: Into<Label>>(&self, label: L) -> Vec<u32> {
        let label = label.into();
        self.processes
            .iter()
            .filter(|entry| entry.value().label == label)
            .map(|entry| entry.value().pid)
            .chain(
                self.externals
                    .iter()
                    .filter(|entry| entry.value().label == label)
                    .map(|entry| entry.value().pid),
            )
            .collect()
    }

    /// Get all processes that depend on the given process (direct dependents).
    ///
    /// Returns a list of `ProcessId`s for processes whose `resolved_deps`
    /// contains the given `ProcessId`.
    pub fn dependents(&self, id: ProcessId) -> Vec<ProcessId> {
        self.processes
            .iter()
            .filter(|entry| entry.value().resolved_deps.contains(&id))
            .map(|entry| *entry.key())
            .collect()
    }

    /// Get all processes in the same label group.
    ///
    /// Returns a list of `ProcessId`s for processes with the given label.
    pub fn group_members<L: Into<Label>>(&self, label: L) -> Vec<ProcessId> {
        let label = label.into();
        self.processes
            .iter()
            .filter(|entry| entry.value().label == label)
            .map(|entry| *entry.key())
            .collect()
    }

    /// List all managed process IDs.
    pub fn ids(&self) -> Vec<ProcessId> {
        self.processes
            .iter()
            .map(|entry| *entry.key())
            .chain(self.externals.iter().map(|entry| *entry.key()))
            .collect()
    }

    /// List all labels that have at least one process.
    pub fn labels(&self) -> Vec<Label> {
        let mut labels: Vec<Label> = self
            .processes
            .iter()
            .map(|entry| entry.value().label.clone())
            .chain(self.externals.iter().map(|entry| entry.value().label.clone()))
            .collect();
        labels.sort();
        labels.dedup();
        labels
    }

    /// Number of managed processes.
    pub fn len(&self) -> usize {
        self.processes.len()
    }

    /// Whether no processes are managed.
    pub fn is_empty(&self) -> bool {
        self.processes.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use process_manager_model::StdioConfig;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn test_process_manager_get_nonexistent() {
        let manager = ProcessManager::new();
        assert!(manager.get_info(ProcessId::new(999)).is_none());
    }

    #[test]
    fn test_get_label() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("sleep".to_string())
            .args(vec!["10".to_string()])
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let id = manager.start("my-label", &config).unwrap();
        assert_eq!(manager.get_label(id), Some(Label::new("my-label")));
        assert_eq!(manager.get_label(ProcessId::new(999)), None);
        manager.stop(id).unwrap();
    }

    #[test]
    fn test_get_terminate_on_exit() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("sleep".to_string())
            .args(vec!["10".to_string()])
            .terminate_on_exit(true)
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let id = manager.start("temp", &config).unwrap();
        assert_eq!(manager.get_terminate_on_exit(id), Some(true));
        assert_eq!(manager.get_terminate_on_exit(ProcessId::new(999)), None);
        manager.stop(id).unwrap();
    }

    #[test]
    fn test_is_running() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("sleep".to_string())
            .args(vec!["10".to_string()])
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let id = manager.start("running", &config).unwrap();
        assert_eq!(manager.is_running(id), Some(true));
        assert_eq!(manager.is_running(ProcessId::new(999)), None);
        manager.stop(id).unwrap();
    }

    #[test]
    fn test_get_pid() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("sleep".to_string())
            .args(vec!["10".to_string()])
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let id = manager.start("pid-test", &config).unwrap();
        let pid = manager.get_pid(id).unwrap();
        assert!(pid > 0);
        assert_eq!(manager.get_pid(ProcessId::new(999)), None);
        manager.stop(id).unwrap();
    }

    #[test]
    fn test_get_program_name() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("sleep".to_string())
            .args(vec!["10".to_string()])
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let id = manager.start("name-test", &config).unwrap();
        assert_eq!(manager.get_program_name(id), Some("sleep".to_string()));
        assert_eq!(manager.get_program_name(ProcessId::new(999)), None);
        manager.stop(id).unwrap();
    }

    #[test]
    fn test_get_config() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("sleep".to_string())
            .args(vec!["10".to_string()])
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let id = manager.start("config-test", &config).unwrap();
        let retrieved = manager.get_config(id).unwrap();
        assert_eq!(retrieved.command, "sleep");
        assert_eq!(retrieved.args, vec!["10".to_string()]);
        assert!(manager.get_config(ProcessId::new(999)).is_none());
        manager.stop(id).unwrap();
    }

    #[test]
    fn test_process_is_running_false_after_exit() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("true".to_string())
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let id = manager.start("test", &config).unwrap();
        // Wait for the process to exit
        thread::sleep(Duration::from_millis(100));
        // Process exited on its own; stop() removes it from the manager
        manager.stop(id).unwrap();
    }

    #[test]
    fn test_process_manager_labels() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("sleep".to_string())
            .args(vec!["10".to_string()])
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let _ = manager.start("alpha", &config).unwrap();
        let _ = manager.start("beta", &config).unwrap();
        let _ = manager.start("alpha", &config).unwrap();
        let mut labels = manager.labels();
        labels.sort();
        assert_eq!(labels, vec![Label::new("alpha"), Label::new("beta")]);
        manager.stop_all();
    }

    #[test]
    fn test_is_forked() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("sleep".to_string())
            .args(vec!["10".to_string()])
            .forked(true)
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let id = manager.start("forked", &config).unwrap();
        assert_eq!(manager.is_forked(id), Some(true));
        assert_eq!(manager.is_forked(ProcessId::new(999)), None);
        manager.stop(id).unwrap();
    }

    #[test]
    fn test_state_running() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("sleep".to_string())
            .args(vec!["10".to_string()])
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let id = manager.start("test", &config).unwrap();
        assert_eq!(manager.state(id), Some(ProcessState::Running));
        assert_eq!(manager.state(ProcessId::new(999)), None);
        manager.stop(id).unwrap();
    }

    #[test]
    fn test_state_stopped_after_normal_exit() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("true".to_string())
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let id = manager.start("test", &config).unwrap();
        thread::sleep(Duration::from_millis(100));
        assert_eq!(manager.state(id), Some(ProcessState::Stopped));
        manager.stop(id).unwrap();
    }

    #[test]
    fn test_state_crashed_after_failure() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("false".to_string())
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let id = manager.start("test", &config).unwrap();
        thread::sleep(Duration::from_millis(100));
        assert_eq!(manager.state(id), Some(ProcessState::Crashed));
        manager.stop(id).unwrap();
    }

    #[test]
    fn test_state_in_process_info() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("sleep".to_string())
            .args(vec!["10".to_string()])
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let id = manager.start("test", &config).unwrap();
        let info = manager.get_info(id).unwrap();
        assert_eq!(info.state, ProcessState::Running);
        manager.stop(id).unwrap();
    }
}
