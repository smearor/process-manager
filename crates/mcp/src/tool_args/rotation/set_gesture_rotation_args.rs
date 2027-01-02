//! `SetGestureRotationArgs` - arguments for the `set_gesture_rotation` tool.

use process_manager_model::InstanceId;
use process_manager_model::Label;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;

/// Arguments for `set_gesture_rotation`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetGestureRotationArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// The contract instance the write targets - a D-Bus path
    /// segment (`[A-Za-z0-9_]`, at most 64 chars; other characters
    /// become `_`); absent selects the canonical surface.
    pub instance: Option<InstanceId>,
    /// `GestureRotation` - enable touch rotation gestures.
    pub enabled: bool,
}
