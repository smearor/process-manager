//! `ProcessIdArgs` - arguments for tools selecting one process by id.

use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;

/// Arguments for `stop_process` and `restart_process`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct ProcessIdArgs {
    /// Identifier of the process, as returned by `list_processes` or
    /// `start_process`.
    pub id: ProcessId,
}
