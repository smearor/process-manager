//! `SetAnimationZoomArgs` - arguments for the `set_animation_zoom` tool.

use process_manager_model::Label;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;
use smearor_commons_geometry::ScaleFactor;

/// Arguments for `set_animation_zoom`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetAnimationZoomArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `AnimationZoom` (Rotation1) - zoom-out scale during animated rotations.
    pub zoom: ScaleFactor,
}
