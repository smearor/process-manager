//! `SetMarginsArgs` - arguments for the `set_margins` tool.

use process_manager_model::Label;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;
use smearor_commons_layer::Margins;

/// Arguments for `set_margins`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetMarginsArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `Margins` - per-edge pixel offsets (`{"top": 12}` map over the
    /// anchor edges).
    pub margins: Margins,
}
