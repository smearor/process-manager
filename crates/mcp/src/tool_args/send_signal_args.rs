//! `SendSignalArgs` - arguments for the `send_signal` tool.

use process_manager_model::ProcessId;
use process_manager_model::Signal;
use schemars::JsonSchema;
use serde::Deserialize;

/// Arguments for `send_signal`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SendSignalArgs {
    /// Identifier of the process to signal.
    pub id: ProcessId,
    /// The signal to deliver (variant name, e.g. `"SIGUSR_1"`).
    pub signal: Signal,
}
