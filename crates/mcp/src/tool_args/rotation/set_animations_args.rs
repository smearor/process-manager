//! `SetAnimationsArgs` - arguments for the `set_animations` tool.

use process_manager_model::Label;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;

/// Arguments for `set_animations`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetAnimationsArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `Animations` (Rotation1) - animate rotation transitions.
    pub enabled: bool,
}
