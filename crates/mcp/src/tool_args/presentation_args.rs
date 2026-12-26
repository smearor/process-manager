//! Arguments for the `io.smearor.Presentation1` tools - one args type
//! per contract method.

use process_manager_model::Label;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;
use smearor_commons_layer::DisplayMode;
use smearor_commons_layer::SmearorLayer;
use smearor_presentation_model::PresentationProperty;

/// Arguments for `set_mode`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetModeArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `Mode` - `windowed`, `fullscreen` or `layer`.
    pub mode: DisplayMode,
}

/// Arguments for `set_layer`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetLayerArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `Layer` - `background`, `bottom`, `top` or `overlay`; only
    /// effective on layer surfaces.
    pub layer: SmearorLayer,
}

/// Arguments for `set_exclusive_zone`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetExclusiveZoneArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `ExclusiveZone` - pixels reserved along the surface edges; `-2`
    /// asks for the automatic zone.
    pub exclusive_zone: i32,
}

/// Arguments for `report_presentation`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct ReportPresentationArgs {
    /// Identifier of the reporting process.
    pub id: ProcessId,
    /// The `io.smearor.Presentation1` properties the process reports as
    /// its actual state - e.g. `[{"isLayer": true},
    /// {"namespace": "dock"}]`; read-only properties refresh the
    /// mirrored live state only.
    pub properties: Vec<PresentationProperty>,
}
