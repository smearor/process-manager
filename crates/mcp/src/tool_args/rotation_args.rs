//! Arguments for the `io.smearor.Rotation1` tools - one args type per
//! contract method. Setter tools take the `id`/`label` selector
//! (exactly one must be set); `report_rotation` is id-scoped like the
//! contract.

use process_manager_model::Label;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;
use smearor_commons_geometry::Rotation;
use smearor_rotation_model::AnimationKind;
use smearor_rotation_model::FillStrategy;
use smearor_rotation_model::RotationProperty;

/// Arguments for `set_rotation`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetRotationArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// The new view orientation - a snapped turn (`{"QuarterTurn": "Deg90"}`)
    /// or a free angle (`{"Free": <radians>}`).
    pub rotation: Rotation,
}

/// Arguments for `set_fill`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetFillArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `Fill` - grow the child to fill the rotated allocation.
    pub fill: bool,
}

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

/// Arguments for `set_measure_rotated_bounds`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetMeasureRotatedBoundsArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `MeasureRotatedBounds` - report rotated bounds to the layout.
    pub enabled: bool,
}

/// Arguments for `set_gesture_rotation`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetGestureRotationArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `GestureRotation` - enable touch rotation gestures.
    pub enabled: bool,
}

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

/// Arguments for `set_animation_speed_ms`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetAnimationSpeedMsArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `AnimationSpeedMs` (Rotation1) - transition duration in milliseconds.
    pub speed_ms: u64,
}

/// Arguments for `set_animation_overshoot`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetAnimationOvershootArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `AnimationOvershoot` (Rotation1) - overshoot factor of the rotation spring.
    pub overshoot: f64,
}

/// Arguments for `set_animation_zoom`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetAnimationZoomArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `AnimationZoom` (Rotation1) - zoom-out scale during animated rotations.
    pub zoom: f64,
}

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

/// Arguments for `set_input_region`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetInputRegionArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `InputRegion` (Rotation1) - rotate the input region along with the view.
    pub enabled: bool,
}

/// Arguments for `report_rotation`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct ReportRotationArgs {
    /// Identifier of the reporting process.
    pub id: ProcessId,
    /// The `io.smearor.Rotation1` properties the process reports as its
    /// actual state - e.g. `[{"rotation": 270.0}, {"fill": true}]`.
    pub properties: Vec<RotationProperty>,
}
