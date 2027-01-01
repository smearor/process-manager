use crate::process::InstanceId;
use serde::Deserialize;
use serde::Serialize;
use smearor_presentation_model::PresentationConfig;
use smearor_rotation_model::RotationConfig;
use smearor_theme_model::StyleConfig;
use smearor_translucency_model::SurfaceConfig;

/// Desired contract state of one named instance - the per-instance
/// shadow of the canonical `config.{rotation,surface,style,presentation}`
/// on [`crate::config::ProcessConfig`].
///
/// Written by `Set*Property`/`Apply*` arms carrying an instance
/// selector and by report ingest (desired follows live for adopted
/// externals). The `id` is the sanitized D-Bus path segment - the
/// instance serves `/io/smearor/<Contract>/<id>` on its bus name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InstanceConfig {
    /// The instance's D-Bus path segment (`/io/smearor/Surface/<id>`).
    pub id: InstanceId,
    /// Desired `io.smearor.Rotation1` state for this instance.
    #[serde(default)]
    pub rotation: Option<RotationConfig>,
    /// Desired `io.smearor.Surface1` state for this instance.
    #[serde(default)]
    pub surface: Option<SurfaceConfig>,
    /// Desired `io.smearor.Style1` state for this instance.
    #[serde(default)]
    pub style: Option<StyleConfig>,
    /// Desired `io.smearor.Presentation1` state for this instance.
    #[serde(default)]
    pub presentation: Option<PresentationConfig>,
}

impl InstanceConfig {
    /// An empty desired state for instance `id` - every contract slot
    /// starts `None`.
    pub fn new(id: InstanceId) -> Self {
        Self {
            id,
            rotation: None,
            surface: None,
            style: None,
            presentation: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Round-trip: the id serializes as the bare segment string,
    /// contract slots stay absent-friendly.
    #[test]
    fn instance_config_serde_roundtrip() {
        let mut config = InstanceConfig::new(InstanceId::from_id("north").unwrap());
        config.surface = Some(SurfaceConfig::default());
        let json = serde_json::to_value(&config).unwrap();
        assert_eq!(json["id"], "north");
        let back: InstanceConfig = serde_json::from_value(json).unwrap();
        assert_eq!(back.id.as_str(), "north");
        assert!(back.rotation.is_none());
        assert!(back.surface.is_some());
    }

    /// Minimal wire form: only `id` is required.
    #[test]
    fn instance_config_decodes_from_id_only() {
        let back: InstanceConfig = serde_json::from_str(r#"{"id":"main-left"}"#).unwrap();
        assert_eq!(back.id.as_str(), "main_left");
        assert!(back.presentation.is_none());
    }
}
