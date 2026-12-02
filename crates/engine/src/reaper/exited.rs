use process_manager_model::Label;
use process_manager_model::ProcessConfig;
use process_manager_model::ProcessId;
use process_manager_model::ProcessState;
use std::process::ExitStatus;
use std::sync::Arc;

/// Information about a process that the reaper has detected as exited.
///
/// Collected during the poll pass, then used to remove the process from the
/// `DashMap` and emit a `ProcessExitEvent`.
#[derive(Debug)]
#[must_use]
pub(crate) struct ExitedProcess {
    /// The ID of the process that exited.
    pub id: ProcessId,

    /// The label of the process that exited.
    pub label: Label,

    /// The program name of the process that exited.
    pub program_name: String,

    /// The PID of the process that exited.
    pub pid: u32,

    /// Whether the process should be restarted (from `config.restart_on_exit`).
    pub restart_on_exit: bool,

    /// The exit status of the process, if available.
    pub exit_status: Option<ExitStatus>,

    /// The lifecycle state at the time of exit (`Stopped`, `Crashed`, or `Failed`).
    pub state: ProcessState,

    /// The restart config for this process (if `restart_on_exit`).
    /// Carries `Arc<ProcessConfig>` and label to avoid re-reading from the `DashMap`.
    pub restart_config: Option<(Arc<ProcessConfig>, Label)>,
}
