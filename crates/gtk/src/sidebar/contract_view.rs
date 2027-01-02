//! `ContractView` - the contract slice one endpoint's rows read:
//! canonical (flat `ProcessInfo`/`config` fields) or a named
//! instance's join of `info.instances[i]` + `config.instances[i]`.
//! All borrows; `apply` rebuilds it per pass and hands it to the
//! populate closures.

use crate::sidebar::contract_report::ContractReport;
use process_manager_client::theme_model::StyleConfig;
use process_manager_client::theme_model::StyleReport;
use process_manager_client::translucency_model::SurfaceConfig;
use process_manager_client::translucency_model::SurfaceReport;
use process_manager_model::InstanceId;
use process_manager_model::ProcessInfo;
use process_manager_model::SmearorInterface;
use smearor_commons_geometry::Rotation;
use smearor_commons_layer::DisplayMode;
use smearor_commons_layer::SmearorLayer;
use smearor_presentation_model::PresentationConfig;
use smearor_presentation_model::PresentationReport;
use smearor_rotation_model::RotationConfig;
use smearor_rotation_model::RotationReport;

/// The contract slice one endpoint's rows read - canonical (flat
/// `ProcessInfo`/`config` fields) or a named instance's join of
/// `info.instances[i]` + `config.instances[i]`. All borrows; rebuilt
/// per apply pass.
pub(crate) struct ContractView<'a> {
    /// `None` = canonical slice; `Some` inside an instance section.
    /// Carried as identity - commands stamp via `send`, not the view.
    #[allow(dead_code)]
    pub instance: Option<&'a InstanceId>,
    /// Interfaces this endpoint serves (`info.capabilities` /
    /// `instances[i].capabilities` - never the union, s. P3c).
    pub capabilities: &'a [SmearorInterface],
    /// View-orientation mirror (`info.rotation` /
    /// `instances[i].rotation`).
    pub rotation: Option<Rotation>,
    /// Live mirror of `io.smearor.Rotation1` read-only properties -
    /// same type as the flat field.
    pub rotation_report: &'a RotationReport,
    /// Live mirror of `io.smearor.Style1` read-only properties.
    pub style_report: &'a StyleReport,
    /// Live mirror of `io.smearor.Surface1` read-only properties.
    pub surface_report: &'a SurfaceReport,
    /// Live mirror of `io.smearor.Presentation1` read-only properties.
    pub presentation_report: &'a PresentationReport,
    /// Desired `io.smearor.Rotation1` state - flat `config.rotation`
    /// / `config.instances[i].rotation`.
    pub rotation_config: Option<&'a RotationConfig>,
    /// Desired `io.smearor.Style1` state.
    pub style_config: Option<&'a StyleConfig>,
    /// Desired `io.smearor.Surface1` state.
    pub surface_config: Option<&'a SurfaceConfig>,
    /// Desired `io.smearor.Presentation1` state.
    pub presentation_config: Option<&'a PresentationConfig>,
}

impl<'a> ContractView<'a> {
    /// The flat-field slice - today's behaviour.
    pub fn canonical(info: &'a ProcessInfo) -> Self {
        Self {
            instance: None,
            capabilities: &info.capabilities,
            rotation: info.rotation,
            rotation_report: &info.rotation_report,
            style_report: &info.style_report,
            surface_report: &info.surface_report,
            presentation_report: &info.presentation_report,
            rotation_config: info.config.rotation.as_ref(),
            style_config: info.config.style.as_ref(),
            surface_config: info.config.surface.as_ref(),
            presentation_config: info.config.presentation.as_ref(),
        }
    }

    /// The join for instance `id` - `None` when `info.instances`
    /// carries no entry (desired-only instances have no live slot
    /// yet, so the section stays hidden, matching the group gating).
    /// Drives the instance sections (P5c).
    pub fn instance(info: &'a ProcessInfo, id: &'a InstanceId) -> Option<Self> {
        let live = info.instance(id)?;
        let config = info.config.instance(id);
        Some(Self {
            instance: Some(id),
            capabilities: &live.capabilities,
            rotation: live.rotation,
            rotation_report: &live.rotation_report,
            style_report: &live.style_report,
            surface_report: &live.surface_report,
            presentation_report: &live.presentation_report,
            rotation_config: config.and_then(|config| config.rotation.as_ref()),
            style_config: config.and_then(|config| config.style.as_ref()),
            surface_config: config.and_then(|config| config.surface.as_ref()),
            presentation_config: config.and_then(|config| config.presentation.as_ref()),
        })
    }

    /// `PresentationReport::supported_modes` - the `Mode` domain the
    /// value-domain filter reads.
    pub fn supported_modes(&self) -> &[DisplayMode] {
        &self.presentation_report.supported_modes
    }

    /// `PresentationReport::supported_layers` - the `Layer` domain.
    pub fn supported_layers(&self) -> &[SmearorLayer] {
        &self.presentation_report.supported_layers
    }

    /// The report's `supported_properties` list for a contract group
    /// - the D-Bus property names the endpoint declared.
    pub fn supported_names(&self, report: ContractReport) -> &[String] {
        match report {
            ContractReport::Rotation => &self.rotation_report.supported_properties,
            ContractReport::Style => &self.style_report.supported_properties,
            ContractReport::Surface => &self.surface_report.supported_properties,
            ContractReport::Presentation => &self.presentation_report.supported_properties,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use process_manager_client::translucency_model::SurfaceConfig;
    use process_manager_model::ContractInstance;
    use process_manager_model::InstanceConfig;
    use process_manager_model::Label;
    use process_manager_model::ProcessConfig;
    use process_manager_model::ProcessId;
    use process_manager_model::ProcessState;
    use process_manager_model::SpawnSequence;
    use std::sync::Arc;

    /// A minimal `ProcessInfo` - surface capability plus a desired
    /// `Hidden`, so the canonical slice has values to read.
    fn info() -> ProcessInfo {
        ProcessInfo {
            id: ProcessId::new(3),
            pid: 42,
            program_name: "app".to_string(),
            label: Label::new("test"),
            terminate_on_exit: true,
            config: Arc::new(
                ProcessConfig::builder()
                    .command("app")
                    .surface(Some(SurfaceConfig {
                        hidden: Some(true),
                        ..Default::default()
                    }))
                    .build(),
            ),
            rotation: Some(Rotation::from_degrees(90.0)),
            state: ProcessState::Running,
            spawn_sequence: SpawnSequence::new(0),
            spawned_at: None,
            restart_count: 0,
            capabilities: vec![SmearorInterface::Surface],
            rotation_report: RotationReport::default(),
            presentation_report: PresentationReport::default(),
            style_report: StyleReport::default(),
            surface_report: SurfaceReport::default(),
            external: false,
            bus_name: None,
            instances: Vec::new(),
        }
    }

    /// The canonical slice reads the flat fields bit-identically.
    #[test]
    fn canonical_view_reads_the_flat_fields() {
        let info = info();
        let view = ContractView::canonical(&info);
        assert!(view.instance.is_none());
        assert_eq!(view.capabilities, [SmearorInterface::Surface]);
        assert_eq!(view.rotation, Some(Rotation::from_degrees(90.0)));
        assert!(std::ptr::eq(view.rotation_report, &info.rotation_report));
        assert!(std::ptr::eq(view.style_report, &info.style_report));
        assert!(std::ptr::eq(view.surface_report, &info.surface_report));
        assert!(std::ptr::eq(view.presentation_report, &info.presentation_report));
        assert_eq!(view.surface_config, info.config.surface.as_ref());
        assert!(view.rotation_config.is_none());
        assert!(view.style_config.is_none());
        assert!(view.presentation_config.is_none());
    }

    /// The instance slice joins `info.instances[i]` live state with
    /// `config.instances[i]` desired state; canonical slots stay
    /// out of it.
    #[test]
    fn instance_view_joins_live_and_desired() {
        let north = InstanceId::from_id("north").unwrap();
        let mut live = ContractInstance::new(north.clone());
        live.capabilities = vec![SmearorInterface::Rotation, SmearorInterface::Surface];
        live.rotation = Some(Rotation::from_degrees(180.0));
        live.surface_report.supported_properties = vec!["Hidden".to_string()];
        let mut info = info();
        info.instances.push(live);
        let mut config = (*info.config).clone();
        let mut desired = InstanceConfig::new(north.clone());
        desired.surface = Some(SurfaceConfig {
            hidden: Some(false),
            ..Default::default()
        });
        config.instances.push(desired);
        info.config = Arc::new(config);

        let Some(view) = ContractView::instance(&info, &north) else {
            panic!("instance view for a live instance must exist");
        };
        assert_eq!(view.instance, Some(&north));
        assert_eq!(view.capabilities, [SmearorInterface::Rotation, SmearorInterface::Surface]);
        assert_eq!(view.rotation, Some(Rotation::from_degrees(180.0)));
        assert_eq!(view.surface_report.supported_properties, ["Hidden".to_string()]);
        assert_eq!(view.surface_config.and_then(|config| config.hidden), Some(false));
        // The join never leaks the canonical desired state in.
        assert_ne!(view.surface_config, info.config.surface.as_ref());
        assert!(view.rotation_config.is_none());
    }

    /// An instance with only desired state (no live slot yet) and a
    /// completely unknown id both yield no view.
    #[test]
    fn instance_view_is_none_without_a_live_entry() {
        let north = InstanceId::from_id("north").unwrap();
        let mut info = info();
        let mut config = (*info.config).clone();
        config.instances.push(InstanceConfig::new(north.clone()));
        info.config = Arc::new(config);
        assert!(ContractView::instance(&info, &north).is_none());
        let south = InstanceId::from_id("south").unwrap();
        assert!(ContractView::instance(&info, &south).is_none());
    }
}
