use serde::Deserialize;
use serde::Serialize;
use smearor_commons_layer::DisplayMode;
use smearor_commons_layer::SmearorLayer;
use smearor_presentation_model::PresentationProperty;
use smearor_presentation_model::env;

/// Spawn-time surface presentation injected through
/// `IO_SMEAROR_PRESENTATION_*` environment variables - the
/// desired-state seed for the `io.smearor.Presentation1` contract
/// (smearor-presentation).
///
/// `mode`/`layer`/`exclusive_zone` are the writable contract
/// properties and become env pairs; `is_layer`/`namespace` mirror the
/// contract's read-only live state - the D-Bus state source fills them
/// from `GetAll`/`Report*` so GraphQL readers see the effective
/// presentation without a second probe. `None` leaves the matching
/// variable absent, so the child keeps its own default.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
#[must_use]
pub struct PresentationConfig {
    /// `Mode` - `windowed`, `fullscreen` or `layer`.
    pub mode: Option<DisplayMode>,

    /// `Layer` - the layer-shell level; only meaningful when `mode`
    /// (or the live surface kind) is `layer`.
    pub layer: Option<SmearorLayer>,

    /// `ExclusiveZone` - pixels reserved along the surface edges;
    /// [`smearor_presentation_model::property::EXCLUSIVE_ZONE_AUTO`]
    /// asks for the automatic zone.
    pub exclusive_zone: Option<i32>,

    /// `IsLayer` - read-only live state: the surface is a layer
    /// surface. Never injected; recorded reports and `GetAll` fill it.
    pub is_layer: Option<bool>,

    /// `Namespace` - read-only live state: the layer-shell namespace.
    /// Never injected; recorded reports and `GetAll` fill it.
    pub namespace: Option<String>,
}

impl PresentationConfig {
    /// The `(env name, value)` pairs to inject at spawn - one pair per
    /// writable property; the read-only `IsLayer`/`Namespace` live
    /// state never becomes env.
    pub fn env_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = Vec::new();
        if let Some(mode) = self.mode {
            pairs.push((env::IO_SMEAROR_PRESENTATION_MODE, mode.to_string()));
        }
        if let Some(layer) = self.layer {
            pairs.push((env::IO_SMEAROR_PRESENTATION_LAYER, layer.wire_name().to_string()));
        }
        if let Some(zone) = self.exclusive_zone {
            pairs.push((env::IO_SMEAROR_PRESENTATION_EXCLUSIVE_ZONE, zone.to_string()));
        }
        pairs
    }

    /// Applies one `io.smearor.Presentation1` property - the writable
    /// variants land on the desired state, the read-only `IsLayer`/
    /// `Namespace` variants update the mirrored live state.
    pub fn apply(&mut self, property: PresentationProperty) {
        match property {
            PresentationProperty::Mode(mode) => self.mode = Some(mode),
            PresentationProperty::Layer(layer) => self.layer = Some(layer),
            PresentationProperty::ExclusiveZone(zone) => self.exclusive_zone = Some(zone),
            PresentationProperty::IsLayer(is_layer) => self.is_layer = Some(is_layer),
            PresentationProperty::Namespace(namespace) => self.namespace = Some(namespace),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_env_pairs_empty() {
        assert!(PresentationConfig::default().env_pairs().is_empty());
    }

    #[test]
    fn test_env_pairs_writable_only() {
        let config = PresentationConfig {
            mode: Some(DisplayMode::Layer),
            layer: Some(SmearorLayer::Top),
            exclusive_zone: Some(24),
            is_layer: Some(true),
            namespace: Some("photo-book".to_string()),
        };
        assert_eq!(
            config.env_pairs(),
            vec![
                ("IO_SMEAROR_PRESENTATION_MODE", "layer".to_string()),
                ("IO_SMEAROR_PRESENTATION_LAYER", "top".to_string()),
                ("IO_SMEAROR_PRESENTATION_EXCLUSIVE_ZONE", "24".to_string()),
            ]
        );
    }

    /// `apply` round-trips with the contract's wire codec: writable
    /// properties land on the desired fields, read-only ones on the
    /// mirrored live state.
    #[test]
    fn test_apply() {
        let mut config = PresentationConfig::default();
        config.apply(PresentationProperty::from_wire("Mode", "fullscreen").expect("parses"));
        assert_eq!(config.mode, Some(DisplayMode::Fullscreen));
        config.apply(PresentationProperty::ExclusiveZone(-2));
        assert_eq!(config.exclusive_zone, Some(-2));
        config.apply(PresentationProperty::IsLayer(true));
        assert_eq!(config.is_layer, Some(true));
        config.apply(PresentationProperty::Namespace("dock".to_string()));
        assert_eq!(config.namespace.as_deref(), Some("dock"));
    }

    #[test]
    fn test_serde_field_names() {
        let config: PresentationConfig = serde_json::from_str(r#"{"mode":"layer","layer":"top","exclusiveZone":32}"#).unwrap_or_default();
        assert_eq!(config.mode, Some(DisplayMode::Layer));
        assert_eq!(config.layer, Some(SmearorLayer::Top));
        assert_eq!(config.exclusive_zone, Some(32));
    }
}
