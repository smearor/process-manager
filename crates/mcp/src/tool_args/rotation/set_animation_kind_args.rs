//! `SetAnimationKindArgs` - arguments for the `set_animation_kind` tool.

use process_manager_model::Label;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;
use smearor_rotation_model::AnimationKind;

/// Arguments for `set_animation_kind`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetAnimationKindArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `AnimationKind` (Rotation1) - which transition animation runs.
    pub kind: AnimationKind,
}
