use crate::manager::ProcessManagerError;
use crate::process::ExternalProcess;
use crate::process::Process;
use crate::profile::ContractProfileStore;
use crate::reaper::ReaperHandle;
use crate::reaper::reaper_loop;
use dashmap::DashMap;
use process_manager_model::ProcessExitEvent;
use process_manager_model::ProcessId;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;

mod contracts;
mod external;
mod lifecycle;
mod profiles;
mod query;
mod signal;
mod spawn;
/// Manages multiple child processes.
///
/// Uses `DashMap` for concurrent access (matching swipe-launcher's pattern).
/// Supports both `ProcessId`-based and label-based operations.
#[must_use]
pub struct ProcessManager {
    processes: Arc<DashMap<ProcessId, Process>>,
    /// Discovered external processes - smearor apps not spawned by the
    /// manager, adopted while they own their well-known bus name.
    externals: Arc<DashMap<ProcessId, ExternalProcess>>,
    next_id: AtomicU64,
    next_spawn_sequence: AtomicU64,
    /// Optional reaper thread handle.
    reaper: Option<ReaperHandle>,
    /// Contract-profile persistence - resolved on `start` when
    /// `config.contract_profile` is set and serving the profile
    /// `ControlCommand`s. `None` on managers without a store (embedded
    /// consumers, tests) - profile requests warn and proceed.
    profile_store: Option<ContractProfileStore>,
}

impl std::fmt::Debug for ProcessManager {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProcessManager")
            .field("process_count", &self.processes.len())
            .field("next_id", &self.next_id.load(Ordering::Relaxed))
            .field("has_reaper", &self.reaper.is_some())
            .finish()
    }
}

impl ProcessManager {
    /// Create a new `ProcessManager` without a reaper thread.
    ///
    /// Process exit is detected lazily via `is_running()` / `wait()`.
    pub fn new() -> Self {
        Self {
            processes: Arc::new(DashMap::new()),
            externals: Arc::new(DashMap::new()),
            next_id: AtomicU64::new(1),
            next_spawn_sequence: AtomicU64::new(1),
            reaper: None,
            profile_store: None,
        }
    }

    /// Installs the [`ContractProfileStore`] resolved against
    /// `config.contract_profile` on `start` and serving the profile
    /// `ControlCommand`s. The daemon sets this after construction;
    /// managers without a store treat profile requests as warnings.
    pub fn set_profile_store(&mut self, store: ContractProfileStore) {
        self.profile_store = Some(store);
    }

    /// The configured [`ContractProfileStore`], if any.
    pub fn profiles(&self) -> Option<&ContractProfileStore> {
        self.profile_store.as_ref()
    }

    /// Create a new `ProcessManager` with a reaper thread.
    ///
    /// The reaper uses non-blocking `try_wait()` on all tracked processes
    /// every `poll_interval` and emits `ProcessExitEvent`s to the provided
    /// channel. This prevents zombies without blocking a thread per process.
    pub fn with_reaper(poll_interval: Duration, exit_sender: Sender<ProcessExitEvent>) -> Result<Self, ProcessManagerError> {
        let processes = Arc::new(DashMap::new());
        let stop_flag = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let processes_clone = Arc::clone(&processes);

        let stop_flag_clone = stop_flag.clone();
        let exit_sender_clone = exit_sender.clone();
        let thread_handle = thread::Builder::new()
            .name("process-reaper".to_string())
            .spawn(move || {
                reaper_loop(processes_clone, poll_interval, &exit_sender, &stop_flag_clone);
            })
            .map_err(ProcessManagerError::ReaperThreadFailed)?;

        Ok(Self {
            processes,
            externals: Arc::new(DashMap::new()),
            next_id: AtomicU64::new(1),
            next_spawn_sequence: AtomicU64::new(1),
            reaper: Some(ReaperHandle::new(stop_flag, thread_handle, exit_sender_clone)),
            profile_store: None,
        })
    }
}

impl Default for ProcessManager {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for ProcessManager {
    fn drop(&mut self) {
        // Drop the reaper first to stop the background thread
        self.reaper.take();
        // Terminate all processes with terminate_on_exit = true
        self.stop_terminate_on_exit();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process_manager_new_is_empty() {
        let manager = ProcessManager::new();
        assert!(manager.is_empty());
        assert_eq!(manager.len(), 0);
    }
}
