//! `StyleContractWire` - decode target for `contracts.style` (the
//! `Style1` live report).

use serde::Deserialize;

/// Decode target for `contracts.style`.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct StyleContractWire {
    /// `knownColorNames` (`null` while unreported).
    pub known_color_names: Option<Vec<String>>,
    /// `supportedProperties` (`null` while unreported).
    pub supported_properties: Option<Vec<String>>,
}
