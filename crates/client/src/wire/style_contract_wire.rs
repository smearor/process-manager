//! `StyleContractWire` - decode target for `contracts.style` (the
//! `Style1` live report).

use serde::Deserialize;
use smearor_theme_model::NamedColor;
use smearor_theme_model::StyleReport;

/// Decode target for `contracts.style`.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct StyleContractWire {
    /// `knownColorNames` (`null` while unreported).
    pub known_color_names: Option<Vec<String>>,
    /// `supportedProperties` (`null` while unreported).
    pub supported_properties: Option<Vec<String>>,
}

impl From<StyleContractWire> for StyleReport {
    /// `null` getters decode to the report's empty defaults.
    fn from(wire: StyleContractWire) -> Self {
        Self {
            known_color_names: wire.known_color_names.unwrap_or_default().into_iter().map(NamedColor::from).collect(),
            supported_properties: wire.supported_properties.unwrap_or_default(),
        }
    }
}
