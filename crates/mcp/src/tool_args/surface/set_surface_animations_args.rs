//! `SetSurfaceAnimationsArgs` - arguments for the `set_surface_animations` tool.

use process_manager_model::Label;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;

/// Arguments for `set_surface_animations`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetSurfaceAnimationsArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `Animations` (Surface1) - animate opacity transitions.
    pub enabled: bool,
}
