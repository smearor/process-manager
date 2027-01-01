//! `SetFillStrategyArgs` - arguments for the `set_fill_strategy` tool.

use process_manager_model::Label;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;
use smearor_rotation_model::FillStrategy;

/// Arguments for `set_fill_strategy`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetFillStrategyArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `FillStrategy` - how the child scales into the allocation
    /// (`"fit"`, `"cover"` or `"clamp"`).
    pub strategy: FillStrategy,
}
