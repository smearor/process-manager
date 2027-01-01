//! `SetSurfaceAnimationSpeedMsArgs` - arguments for the `set_surface_animation_speed_ms` tool.

use process_manager_model::Label;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;
use smearor_commons_timing::Milliseconds;

/// Arguments for `set_surface_animation_speed_ms`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetSurfaceAnimationSpeedMsArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `AnimationSpeedMs` (Surface1) - transition duration in milliseconds.
    pub speed_ms: Milliseconds,
}
