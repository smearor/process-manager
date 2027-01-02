use crate::process::InstanceId;
use crate::process::SmearorInterface;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Rotation;
use smearor_presentation_model::PresentationReport;
use smearor_rotation_model::RotationReport;
use smearor_theme_model::StyleReport;
use smearor_translucency_model::SurfaceReport;

/// Live contract set of one named instance - the per-instance shadow
/// of the canonical flat fields on [`crate::process::ProcessInfo`]
/// (`rotation`, `*_report`, `capabilities`).
///
/// Pure live side: desired state stays in
/// [`crate::config::InstanceConfig`] (`config.instances`); the
/// GraphQL surface joins both over `id` (see `ContractInstanceView`).
/// `instances` on `ProcessInfo` holds named instances only - an empty
/// vec is today's single-instance semantics where the flat fields are
/// the whole contract state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContractInstance {
    /// The instance's D-Bus path segment (`/io/smearor/<Contract>/<id>`).
    pub id: InstanceId,
    /// Contracts this instance serves - its own probe result, not a
    /// copy of the process-level `capabilities` list.
    #[serde(default)]
    pub capabilities: Vec<SmearorInterface>,
    /// The instance's view-orientation mirror - same semantics as the
    /// canonical `rotation` field.
    #[serde(default)]
    pub rotation: Option<Rotation>,
    /// Live mirror of the instance's `io.smearor.Rotation1` read-only
    /// properties - same type as the canonical report.
    #[serde(default)]
    pub rotation_report: RotationReport,
    /// Live mirror of the instance's `io.smearor.Presentation1`
    /// read-only properties.
    #[serde(default)]
    pub presentation_report: PresentationReport,
    /// Live mirror of the instance's `io.smearor.Style1` read-only
    /// properties.
    #[serde(default)]
    pub style_report: StyleReport,
    /// Live mirror of the instance's `io.smearor.Surface1` read-only
    /// properties.
    #[serde(default)]
    pub surface_report: SurfaceReport,
}

impl ContractInstance {
    /// An empty live state for instance `id` - first observation of an
    /// unknown instance records this entry (report ingest counts).
    pub fn new(id: InstanceId) -> Self {
        Self {
            id,
            capabilities: Vec::new(),
            rotation: None,
            rotation_report: RotationReport::default(),
            presentation_report: PresentationReport::default(),
            style_report: StyleReport::default(),
            surface_report: SurfaceReport::default(),
        }
    }

    /// The mutable entry of `id` in `instances`, creating an empty
    /// one for unknown ids - report ingest on an unseen instance
    /// records the first observation rather than dropping it.
    pub fn lookup_or_insert<'a>(instances: &'a mut Vec<Self>, id: &InstanceId) -> &'a mut Self {
        let index = match instances.iter().position(|entry| &entry.id == id) {
            Some(index) => index,
            None => {
                instances.push(Self::new(id.clone()));
                instances.len() - 1
            }
        };
        &mut instances[index]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Round-trip: `id` serializes as the bare segment, reports
    /// survive intact.
    #[test]
    fn contract_instance_serde_roundtrip() {
        let mut instance = ContractInstance::new(InstanceId::from_id("north").unwrap());
        instance.capabilities.push(SmearorInterface::Surface);
        let json = serde_json::to_value(&instance).unwrap();
        assert_eq!(json["id"], "north");
        assert!(json.get("rotationReport").is_some());
        let back: ContractInstance = serde_json::from_value(json).unwrap();
        assert_eq!(back, instance);
    }

    /// Minimal wire form: only `id` is required.
    #[test]
    fn contract_instance_decodes_from_id_only() {
        let back: ContractInstance = serde_json::from_str(r#"{"id":"main-left"}"#).unwrap();
        assert_eq!(back.id.as_str(), "main_left");
        assert!(back.capabilities.is_empty());
    }
}
