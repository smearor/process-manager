//! `StartToolArgs` - arguments for the `start_process` tool.

use process_manager_model::Label;
use process_manager_model::StartProcessArgs;
use schemars::JsonSchema;
use serde::Deserialize;

/// Arguments for `start_process` - the process group label plus the
/// spawn parameters (only `config.command` is required).
#[derive(Debug, Deserialize, JsonSchema)]
pub struct StartToolArgs {
    /// The label the spawned process is registered under - groups
    /// processes for `stop_label`/`restart_label` operations.
    pub label: Label,
    /// Spawn parameters; unset fields keep the engine defaults.
    pub config: StartProcessArgs,
}
