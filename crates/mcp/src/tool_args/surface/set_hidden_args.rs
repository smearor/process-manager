//! `SetHiddenArgs` - arguments for the `set_hidden` tool.

use process_manager_model::Label;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;

/// Arguments for `set_hidden`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetHiddenArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `Hidden` - unmap the surface while the process keeps running.
    pub enabled: bool,
}
