//! `SetFillArgs` - arguments for the `set_fill` tool.

use process_manager_model::Label;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;

/// Arguments for `set_fill`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetFillArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `Fill` - grow the child to fill the rotated allocation.
    pub fill: bool,
}
