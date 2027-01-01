//! `PresentationFields` - the borrowed desired/live slot pair for
//! `io.smearor.Presentation1`.
//!
//! The single implementation of every `Presentation1` field
//! resolution; `PresentationContractView` delegates to these methods.

use smearor_commons_layer::DisplayMode;
use smearor_commons_layer::KeyboardInteractivity;
use smearor_commons_layer::Margins;
use smearor_commons_layer::SmearorLayer;
use smearor_presentation_model::PresentationConfig;
use smearor_presentation_model::PresentationReport;

/// Desired `PresentationConfig` slot paired with the live
/// `PresentationReport` mirror.
#[derive(Debug, Clone, Copy, Default)]
pub struct PresentationFields<'a> {
    /// Desired `Presentation1` config slot.
    pub desired: Option<&'a PresentationConfig>,
    /// Live `Presentation1` report mirror.
    pub report: Option<&'a PresentationReport>,
}

impl PresentationFields<'_> {
    /// `Mode` (Presentation1) - the desired surface mode.
    pub fn mode(&self) -> Option<DisplayMode> {
        self.desired?.mode
    }

    /// `Layer` (Presentation1) - the desired layer-shell level.
    pub fn layer(&self) -> Option<SmearorLayer> {
        self.desired?.layer
    }

    /// `ExclusiveZone` (Presentation1) - pixels reserved along the
    /// surface edges; `-2` asks for the automatic zone.
    pub fn exclusive_zone(&self) -> Option<i32> {
        self.desired?.exclusive_zone.map(|zone| zone.as_i32())
    }

    /// `IsLayer` (Presentation1) - the live surface is a layer surface.
    pub fn is_layer(&self) -> Option<bool> {
        self.report?.is_layer
    }

    /// `Namespace` (Presentation1) - the layer-shell namespace.
    pub fn namespace(&self) -> Option<String> {
        self.report?.namespace.clone()
    }

    /// `Anchors` (Presentation1) - the edges the desired layer surface
    /// docks to, as the contract's wire names.
    pub fn anchors(&self) -> Option<Vec<String>> {
        self.desired?
            .anchors
            .as_ref()
            .map(|anchors| anchors.as_slice().iter().map(|edge| edge.wire_name().to_string()).collect())
    }

    /// `Margins` (Presentation1) - the desired per-edge pixel offsets,
    /// as the contract's `a{si}` map.
    pub fn margins(&self) -> Option<async_graphql::Json<Margins>> {
        self.desired?.margins.clone().map(async_graphql::Json)
    }

    /// `KeyboardInteractivity` (Presentation1) - the desired
    /// layer-shell keyboard mode.
    pub fn keyboard_interactivity(&self) -> Option<KeyboardInteractivity> {
        self.desired?.keyboard_interactivity
    }

    /// `OnAllWorkspaces` (Presentation1) - the desired all-workspaces
    /// pick (inherent on layer surfaces; no toplevel apply path yet).
    pub fn on_all_workspaces(&self) -> Option<bool> {
        self.desired?.on_all_workspaces
    }

    /// `SupportedProperties` (Presentation1) - the contract properties
    /// the child's presentation backend declares; `None` while
    /// unreported.
    pub fn supported_properties(&self) -> Option<Vec<String>> {
        let names = &self.report?.supported_properties;
        (!names.is_empty()).then(|| names.clone())
    }

    /// `SupportedModes` (Presentation1) - the `Mode` values the
    /// child's backend accepts; `None` while unreported.
    pub fn supported_modes(&self) -> Option<Vec<DisplayMode>> {
        let modes = &self.report?.supported_modes;
        (!modes.is_empty()).then(|| modes.clone())
    }

    /// `SupportedLayers` (Presentation1) - the `Layer` values the
    /// child's backend accepts; `None` while unreported.
    pub fn supported_layers(&self) -> Option<Vec<SmearorLayer>> {
        let layers = &self.report?.supported_layers;
        (!layers.is_empty()).then(|| layers.clone())
    }
}
