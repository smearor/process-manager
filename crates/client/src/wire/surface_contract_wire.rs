//! `SurfaceContractWire` - decode target for `contracts.surface`
//! (the `Surface1` live report).

use serde::Deserialize;
use smearor_translucency_model::SurfaceRegion;

/// Decode target for `contracts.surface`.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct SurfaceContractWire {
    /// `supportedProperties` (`null` while unreported).
    pub supported_properties: Option<Vec<String>>,
    /// `clickThroughRegion` (`null` while unreported).
    pub click_through_region: Option<SurfaceRegion>,
}
