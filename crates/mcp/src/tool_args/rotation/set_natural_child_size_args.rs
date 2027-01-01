//! `SetNaturalChildSizeArgs` - arguments for the `set_natural_child_size` tool.

use process_manager_model::Label;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;

/// Arguments for `set_natural_child_size`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetNaturalChildSizeArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `NaturalChildSize` - measure the child at its natural size.
    pub enabled: bool,
}
