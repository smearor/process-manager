//! `SetAnimationOvershootArgs` - arguments for the `set_animation_overshoot` tool.

use process_manager_model::InstanceId;
use process_manager_model::Label;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;
use smearor_commons_geometry::Factor;

/// Arguments for `set_animation_overshoot`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetAnimationOvershootArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// The contract instance the write targets - a D-Bus path
    /// segment (`[A-Za-z0-9_]`, at most 64 chars; other characters
    /// become `_`); absent selects the canonical surface.
    pub instance: Option<InstanceId>,
    /// `AnimationOvershoot` (Rotation1) - overshoot factor of the rotation spring.
    pub overshoot: Factor,
}
