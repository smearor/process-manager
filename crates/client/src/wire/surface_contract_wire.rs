//! `SurfaceContractWire` - decode target for `contracts.surface`
//! (the `Surface1` live report).

use serde::Deserialize;
use smearor_translucency_model::SurfaceRegion;
use smearor_translucency_model::SurfaceReport;

/// Decode target for `contracts.surface`.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct SurfaceContractWire {
    /// `supportedProperties` (`null` while unreported).
    pub supported_properties: Option<Vec<String>>,
    /// `clickThroughRegion` (`null` while unreported).
    pub click_through_region: Option<SurfaceRegion>,
}

impl From<SurfaceContractWire> for SurfaceReport {
    /// `null` getters decode to the report's empty defaults.
    fn from(wire: SurfaceContractWire) -> Self {
        Self {
            click_through_region: wire.click_through_region,
            supported_properties: wire.supported_properties.unwrap_or_default(),
        }
    }
}
