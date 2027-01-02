//! `PresentationContractWire` - decode target for
//! `contracts.presentation` (the `Presentation1` live report).

use serde::Deserialize;
use smearor_commons_layer::DisplayMode;
use smearor_commons_layer::SmearorLayer;
use smearor_presentation_model::PresentationReport;

/// Decode target for `contracts.presentation`.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct PresentationContractWire {
    /// `isLayer` (`null` while unreported).
    pub is_layer: Option<bool>,
    /// `namespace` (`null` while unreported).
    pub namespace: Option<String>,
    /// `supportedProperties` (`null` while unreported).
    pub supported_properties: Option<Vec<String>>,
    /// `supportedModes` (`null` while unreported).
    pub supported_modes: Option<Vec<DisplayMode>>,
    /// `supportedLayers` (`null` while unreported).
    pub supported_layers: Option<Vec<SmearorLayer>>,
}

impl From<PresentationContractWire> for PresentationReport {
    /// `null` getters decode to the report's empty defaults.
    fn from(wire: PresentationContractWire) -> Self {
        Self {
            is_layer: wire.is_layer,
            namespace: wire.namespace,
            supported_properties: wire.supported_properties.unwrap_or_default(),
            supported_modes: wire.supported_modes.unwrap_or_default(),
            supported_layers: wire.supported_layers.unwrap_or_default(),
        }
    }
}
