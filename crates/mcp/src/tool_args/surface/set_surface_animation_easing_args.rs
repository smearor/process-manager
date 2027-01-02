//! `SetSurfaceAnimationEasingArgs` - arguments for the `set_surface_animation_easing` tool.

use process_manager_model::InstanceId;
use process_manager_model::Label;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;
use smearor_translucency_model::AnimationEasing;

/// Arguments for `set_surface_animation_easing`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetSurfaceAnimationEasingArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// The contract instance the write targets - a D-Bus path
    /// segment (`[A-Za-z0-9_]`, at most 64 chars; other characters
    /// become `_`); absent selects the canonical surface.
    pub instance: Option<InstanceId>,
    /// `AnimationEasing` (Surface1) - the transition timing curve.
    pub easing: AnimationEasing,
}
