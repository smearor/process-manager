//! Arguments for the `io.smearor.Surface1` tools - one args type per
//! contract method.

use process_manager_model::Label;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;
use smearor_translucency_model::AnimationEasing;
use smearor_translucency_model::SurfaceProperty;

/// Arguments for `set_background`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetBackgroundArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `BackgroundColor` - CSS color of the surface backdrop.
    pub color: String,
    /// `BackgroundOpacity` - opacity of the surface backdrop.
    pub opacity: f64,
}

/// Arguments for `set_child_background`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetChildBackgroundArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `ChildBackgroundColor` - CSS color of the child backdrop.
    pub color: String,
    /// `ChildBackgroundOpacity` - opacity of the child backdrop.
    pub opacity: f64,
}

/// Arguments for `set_click_through`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetClickThroughArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `ClickThrough` - pass input through the surface to windows below.
    pub enabled: bool,
}

/// Arguments for `set_hidden`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetHiddenArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `Hidden` - unmap the surface while the process keeps running.
    pub enabled: bool,
}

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

/// Arguments for `set_surface_animation_speed_ms`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetSurfaceAnimationSpeedMsArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `AnimationSpeedMs` (Surface1) - transition duration in milliseconds.
    pub speed_ms: u64,
}

/// Arguments for `set_surface_animation_easing`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetSurfaceAnimationEasingArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `AnimationEasing` (Surface1) - the transition timing curve.
    pub easing: AnimationEasing,
}

/// Arguments for `report_surface`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct ReportSurfaceArgs {
    /// Identifier of the reporting process.
    pub id: ProcessId,
    /// The `io.smearor.Surface1` properties the process reports as its
    /// actual state - e.g. `[{"backgroundOpacity": 0.5}]`.
    pub properties: Vec<SurfaceProperty>,
}
