//! `io.smearor.*` contract surface - desired-state `set_*_property`
//! write-backs (single + label-wide) and live `apply_*_report` merges.

use super::ProcessManager;
use crate::manager::ProcessManagerError;
use crate::process::ContractSlots;
use process_manager_model::ContractInstance;
use process_manager_model::InstanceId;
use process_manager_model::Label;
use process_manager_model::ProcessConfig;
use process_manager_model::ProcessId;
use smearor_commons_contract::DBusProperty;
use smearor_commons_geometry::Rotation;
use smearor_presentation_model::PresentationConfig;
use smearor_presentation_model::PresentationProperty;
use smearor_presentation_model::PresentationReport;
use smearor_rotation_model::RotationConfig;
use smearor_rotation_model::RotationProperty;
use smearor_rotation_model::RotationReport;
use smearor_theme_model::StyleConfig;
use smearor_theme_model::StyleProperty;
use smearor_theme_model::StyleReport;
use smearor_translucency_model::SurfaceConfig;
use smearor_translucency_model::SurfaceProperty;
use smearor_translucency_model::SurfaceReport;
use std::sync::Arc;
use tracing::debug;

impl ProcessManager {
    /// Merges `property` into `config`'s desired `RotationConfig`, or -
    /// for read-only properties - into the live `report` mirror.
    /// Shared by managed and external targets.
    fn apply_rotation_desired(config: &mut Arc<ProcessConfig>, report: &mut RotationReport, property: RotationProperty) {
        if property.is_writable() {
            let mut desired = (**config).clone();
            desired.rotation.get_or_insert_with(RotationConfig::default).apply(property);
            *config = Arc::new(desired);
        } else {
            // Read-only `SupportedProperties` mirrors the child's
            // reported state - it never merges into the desired
            // config.
            report.apply(property);
        }
    }

    /// Merges `property` into the named instance's desired
    /// `RotationConfig` (`config.instances[segment]`), or - for
    /// read-only properties - into that instance's report mirror
    /// (`instances[segment].rotation_report`). The optimistic write:
    /// an unknown segment grows both entries - the desired state
    /// outlives the endpoint and forwards no-op until it appears.
    fn apply_rotation_desired_instance(
        config: &mut Arc<ProcessConfig>,
        instances: &mut Vec<ContractInstance>,
        segment: &InstanceId,
        property: RotationProperty,
    ) {
        ContractInstance::lookup_or_insert(instances, segment);
        if property.is_writable() {
            let mut desired = (**config).clone();
            desired
                .instance_or_insert(segment)
                .rotation
                .get_or_insert_with(RotationConfig::default)
                .apply(property);
            *config = Arc::new(desired);
        } else {
            ContractInstance::lookup_or_insert(instances, segment).rotation_report.apply(property);
        }
    }

    /// Selects the target slots for a `set_rotation_property` write:
    /// `None` merges into the canonical desired config/report,
    /// `Some` into that named instance's slots.
    fn apply_rotation_desired_at(slots: ContractSlots<'_>, instance: &Option<InstanceId>, property: RotationProperty) {
        match instance {
            None => Self::apply_rotation_desired(slots.config, slots.rotation_report, property),
            Some(segment) => Self::apply_rotation_desired_instance(slots.config, slots.instances, segment, property),
        }
    }

    /// Applies `property` to the desired [`crate::ProcessConfig::rotation`]
    /// of process `id` - mutates the stored [`ProcessConfig`] so the
    /// property carries into the next incarnation on restart (the
    /// matching `IO_SMEAROR_ROTATION_*` env). The running child learns
    /// about the change via the `RotationChanged` domain event; for
    /// externals the merge feeds the event the same way (the
    /// synthesized config never respawns).
    /// [`RotationProperty::Rotation`] covers the `SetRotation` case.
    /// `instance` selects the target: `None` = canonical slots,
    /// `Some` = that named instance's `config.instances[i]` desired
    /// state and `info.instances[i]` live mirror.
    pub fn set_rotation_property(&self, id: ProcessId, instance: Option<InstanceId>, property: RotationProperty) -> Result<(), ProcessManagerError> {
        if let Some(mut process) = self.processes.get_mut(&id) {
            debug!(
                "Set Rotation1.{} of process {} (label='{}', instance={:?}) to '{}'",
                property.dbus_name(),
                id,
                process.label,
                instance,
                property
            );
            Self::apply_rotation_desired_at(process.value_mut().slots(), &instance, property);
            return Ok(());
        }
        let mut external = self.externals.get_mut(&id).ok_or(ProcessManagerError::NotFound(id))?;
        debug!(
            "Set Rotation1.{} of external process {} (label='{}', instance={:?}) to '{}'",
            property.dbus_name(),
            id,
            external.label,
            instance,
            property
        );
        Self::apply_rotation_desired_at(external.value_mut().slots(), &instance, property);
        Ok(())
    }

    /// Applies `property` to the desired `RotationConfig` of every
    /// process under `label` - `Some(i)` targets instance `i` of each
    /// labelled process, `None` their canonical slots. Returns the
    /// `ProcessId`s the property merged into - empty when the label
    /// matches nothing.
    pub fn set_rotation_property_label<L: Into<Label>>(&self, label: L, instance: Option<InstanceId>, property: RotationProperty) -> Vec<ProcessId> {
        let label = label.into();
        let updated = self.for_each_labelled(&label, |slots| Self::apply_rotation_desired_at(slots, &instance, property.clone()));
        debug!(
            "Set Rotation1.{} of {} process(es) under label '{}' (instance={:?}) to '{}'",
            property.dbus_name(),
            updated.len(),
            label,
            instance,
            property
        );
        updated
    }

    /// The current view orientation of process `id`, `None` when the
    /// process has no rotation or does not exist.
    pub fn get_rotation(&self, id: ProcessId) -> Option<Rotation> {
        self.get_config(id)
            .and_then(|config| config.rotation.as_ref().and_then(|rotation| rotation.rotation))
    }

    /// Merges `property` into `config`'s desired `StyleConfig`, or -
    /// for read-only properties - into the live `report` mirror.
    fn apply_style_desired(config: &mut Arc<ProcessConfig>, report: &mut StyleReport, property: StyleProperty) {
        if property.is_writable() {
            let mut desired = (**config).clone();
            desired.style.get_or_insert_with(StyleConfig::default).apply(property);
            *config = Arc::new(desired);
        } else {
            // Read-only `KnownColorNames` mirrors the child's reported
            // state - it never merges into the desired config.
            report.apply(property);
        }
    }

    /// Merges `property` into the named instance's desired
    /// `StyleConfig` (`config.instances[segment]`), or - for read-only
    /// properties - into that instance's report mirror
    /// (`instances[segment].style_report`). The optimistic write: an
    /// unknown segment grows both entries - the desired state
    /// outlives the endpoint and forwards no-op until it appears.
    fn apply_style_desired_instance(config: &mut Arc<ProcessConfig>, instances: &mut Vec<ContractInstance>, segment: &InstanceId, property: StyleProperty) {
        ContractInstance::lookup_or_insert(instances, segment);
        if property.is_writable() {
            let mut desired = (**config).clone();
            desired
                .instance_or_insert(segment)
                .style
                .get_or_insert_with(StyleConfig::default)
                .apply(property);
            *config = Arc::new(desired);
        } else {
            ContractInstance::lookup_or_insert(instances, segment).style_report.apply(property);
        }
    }

    /// Selects the target slots for a `set_style_property` write:
    /// `None` merges into the canonical desired config/report,
    /// `Some` into that named instance's slots.
    fn apply_style_desired_at(slots: ContractSlots<'_>, instance: &Option<InstanceId>, property: StyleProperty) {
        match instance {
            None => Self::apply_style_desired(slots.config, slots.style_report, property),
            Some(segment) => Self::apply_style_desired_instance(slots.config, slots.instances, segment, property),
        }
    }

    /// Applies `property` to the desired [`crate::ProcessConfig::style`]
    /// of process `id` - the typed `io.smearor.Style1` property carries
    /// its value; the merge is infallible once constructed.
    pub fn set_style_property(&self, id: ProcessId, instance: Option<InstanceId>, property: StyleProperty) -> Result<(), ProcessManagerError> {
        if let Some(mut process) = self.processes.get_mut(&id) {
            debug!("Set Style1.{} of process {} (label='{}') to '{}'", property.dbus_name(), id, process.label, property);
            Self::apply_style_desired_at(process.value_mut().slots(), &instance, property);
            return Ok(());
        }
        let mut external = self.externals.get_mut(&id).ok_or(ProcessManagerError::NotFound(id))?;
        debug!(
            "Set Style1.{} of external process {} (label='{}') to '{}'",
            property.dbus_name(),
            id,
            external.label,
            property
        );
        Self::apply_style_desired_at(external.value_mut().slots(), &instance, property);
        Ok(())
    }

    /// Applies `property` to the desired `StyleConfig` of every process
    /// under `label`. Returns the `ProcessId`s the property merged into.
    pub fn set_style_property_label<L: Into<Label>>(&self, label: L, instance: Option<InstanceId>, property: StyleProperty) -> Vec<ProcessId> {
        let label = label.into();
        let updated = self.for_each_labelled(&label, |slots| Self::apply_style_desired_at(slots, &instance, property.clone()));
        debug!(
            "Set Style1.{} of {} process(es) under label '{}' to '{}'",
            property.dbus_name(),
            updated.len(),
            label,
            property
        );
        updated
    }

    /// Merges `property` into `config`'s desired `SurfaceConfig`, or -
    /// for read-only properties - into the live `report` mirror.
    fn apply_surface_desired(config: &mut Arc<ProcessConfig>, report: &mut SurfaceReport, property: SurfaceProperty) {
        if property.is_writable() {
            let mut desired = (**config).clone();
            desired.surface.get_or_insert_with(SurfaceConfig::default).apply(property);
            *config = Arc::new(desired);
        } else {
            // Read-only `ClickThroughRegion` mirrors the child's
            // reported state - it never merges into the desired
            // config.
            report.apply(property);
        }
    }

    /// Merges `property` into the named instance's desired
    /// `SurfaceConfig` (`config.instances[segment]`), or - for read-only
    /// properties - into that instance's report mirror
    /// (`instances[segment].surface_report`). The optimistic write: an
    /// unknown segment grows both entries - the desired state
    /// outlives the endpoint and forwards no-op until it appears.
    fn apply_surface_desired_instance(config: &mut Arc<ProcessConfig>, instances: &mut Vec<ContractInstance>, segment: &InstanceId, property: SurfaceProperty) {
        ContractInstance::lookup_or_insert(instances, segment);
        if property.is_writable() {
            let mut desired = (**config).clone();
            desired
                .instance_or_insert(segment)
                .surface
                .get_or_insert_with(SurfaceConfig::default)
                .apply(property);
            *config = Arc::new(desired);
        } else {
            ContractInstance::lookup_or_insert(instances, segment).surface_report.apply(property);
        }
    }

    /// Selects the target slots for a `set_surface_property` write:
    /// `None` merges into the canonical desired config/report,
    /// `Some` into that named instance's slots.
    fn apply_surface_desired_at(slots: ContractSlots<'_>, instance: &Option<InstanceId>, property: SurfaceProperty) {
        match instance {
            None => Self::apply_surface_desired(slots.config, slots.surface_report, property),
            Some(segment) => Self::apply_surface_desired_instance(slots.config, slots.instances, segment, property),
        }
    }

    /// Applies `property` to the desired [`crate::ProcessConfig::surface`]
    /// of process `id`. Same semantics as
    /// [`Self::set_style_property`].
    pub fn set_surface_property(&self, id: ProcessId, instance: Option<InstanceId>, property: SurfaceProperty) -> Result<(), ProcessManagerError> {
        if let Some(mut process) = self.processes.get_mut(&id) {
            debug!("Set Surface1.{} of process {} (label='{}') to '{}'", property.dbus_name(), id, process.label, property);
            Self::apply_surface_desired_at(process.value_mut().slots(), &instance, property);
            return Ok(());
        }
        let mut external = self.externals.get_mut(&id).ok_or(ProcessManagerError::NotFound(id))?;
        debug!(
            "Set Surface1.{} of external process {} (label='{}') to '{}'",
            property.dbus_name(),
            id,
            external.label,
            property
        );
        Self::apply_surface_desired_at(external.value_mut().slots(), &instance, property);
        Ok(())
    }

    /// Applies `property` to the desired `SurfaceConfig` of every process
    /// under `label`. Returns the `ProcessId`s the property merged into.
    pub fn set_surface_property_label<L: Into<Label>>(&self, label: L, instance: Option<InstanceId>, property: SurfaceProperty) -> Vec<ProcessId> {
        let label = label.into();
        let updated = self.for_each_labelled(&label, |slots| Self::apply_surface_desired_at(slots, &instance, property.clone()));
        debug!(
            "Set Surface1.{} of {} process(es) under label '{}' to '{}'",
            property.dbus_name(),
            updated.len(),
            label,
            property
        );
        updated
    }

    /// Merges `property` into `config`'s desired `PresentationConfig`,
    /// or - for read-only properties - into the live `report` mirror.
    fn apply_presentation_desired(config: &mut Arc<ProcessConfig>, report: &mut PresentationReport, property: PresentationProperty) {
        if property.is_writable() {
            let mut desired = (**config).clone();
            desired.presentation.get_or_insert_with(PresentationConfig::default).apply(property);
            *config = Arc::new(desired);
        } else {
            report.apply(property);
        }
    }

    /// Merges `property` into the named instance's desired
    /// `PresentationConfig` (`config.instances[segment]`), or - for read-only
    /// properties - into that instance's report mirror
    /// (`instances[segment].presentation_report`). The optimistic write: an
    /// unknown segment grows both entries - the desired state
    /// outlives the endpoint and forwards no-op until it appears.
    fn apply_presentation_desired_instance(
        config: &mut Arc<ProcessConfig>,
        instances: &mut Vec<ContractInstance>,
        segment: &InstanceId,
        property: PresentationProperty,
    ) {
        ContractInstance::lookup_or_insert(instances, segment);
        if property.is_writable() {
            let mut desired = (**config).clone();
            desired
                .instance_or_insert(segment)
                .presentation
                .get_or_insert_with(PresentationConfig::default)
                .apply(property);
            *config = Arc::new(desired);
        } else {
            ContractInstance::lookup_or_insert(instances, segment).presentation_report.apply(property);
        }
    }

    /// Selects the target slots for a `set_presentation_property` write:
    /// `None` merges into the canonical desired config/report,
    /// `Some` into that named instance's slots.
    fn apply_presentation_desired_at(slots: ContractSlots<'_>, instance: &Option<InstanceId>, property: PresentationProperty) {
        match instance {
            None => Self::apply_presentation_desired(slots.config, slots.presentation_report, property),
            Some(segment) => Self::apply_presentation_desired_instance(slots.config, slots.instances, segment, property),
        }
    }

    /// Applies `property` to the desired [`crate::ProcessConfig::presentation`]
    /// of process `id`. Same semantics as
    /// [`Self::set_surface_property`].
    pub fn set_presentation_property(&self, id: ProcessId, instance: Option<InstanceId>, property: PresentationProperty) -> Result<(), ProcessManagerError> {
        if let Some(mut process) = self.processes.get_mut(&id) {
            debug!("Set Presentation1.{} of process {} (label='{}') to '{}'", property.dbus_name(), id, process.label, property);
            Self::apply_presentation_desired_at(process.value_mut().slots(), &instance, property);
            return Ok(());
        }
        let mut external = self.externals.get_mut(&id).ok_or(ProcessManagerError::NotFound(id))?;
        debug!(
            "Set Presentation1.{} of external process {} (label='{}') to '{}'",
            property.dbus_name(),
            id,
            external.label,
            property
        );
        Self::apply_presentation_desired_at(external.value_mut().slots(), &instance, property);
        Ok(())
    }

    /// Applies `property` to the desired `PresentationConfig` of every
    /// process under `label`. Returns the `ProcessId`s the property
    /// merged into.
    pub fn set_presentation_property_label<L: Into<Label>>(&self, label: L, instance: Option<InstanceId>, property: PresentationProperty) -> Vec<ProcessId> {
        let label = label.into();
        let updated = self.for_each_labelled(&label, |slots| Self::apply_presentation_desired_at(slots, &instance, property.clone()));
        debug!(
            "Set Presentation1.{} of {} process(es) under label '{}' to '{}'",
            property.dbus_name(),
            updated.len(),
            label,
            property
        );
        updated
    }

    /// Runs `apply` on the [`ContractSlots`] of every process and
    /// external under `label` - the shared iteration behind
    /// `set_*_property_label` so the managed/external loops and the
    /// canonical/instance routing exist once, not twice per contract.
    /// Returns the `ProcessId`s whose slots were written.
    fn for_each_labelled(&self, label: &Label, mut apply: impl FnMut(ContractSlots<'_>)) -> Vec<ProcessId> {
        let mut updated = Vec::new();
        for mut entry in self.processes.iter_mut() {
            let slots = entry.value_mut().slots();
            if *slots.label == *label {
                apply(slots);
                updated.push(entry.id);
            }
        }
        for mut entry in self.externals.iter_mut() {
            let slots = entry.value_mut().slots();
            if *slots.label == *label {
                apply(slots);
                updated.push(entry.id);
            }
        }
        updated
    }

    /// Applies one reported `io.smearor.Rotation1` property to the
    /// process's live report mirror - the child's `PropertiesChanged`
    /// ingest. Reported values never merge into the desired
    /// [`crate::ProcessConfig`]: the desired state only moves through
    /// the `set_*_property` path and full `GetAll` refreshes, so a
    /// transient (animated) reported value cannot bounce back as a
    /// `Properties.Set`.
    ///
    /// `instance` selects the mirror: `None` = the canonical flat
    /// fields, `Some` = that named instance's reports - an unknown id
    /// grows `instances` observation-driven (the bus is
    /// authoritative, not `config.instances`).
    pub fn apply_rotation_report(&self, id: ProcessId, instance: Option<InstanceId>, property: RotationProperty) -> Result<(), ProcessManagerError> {
        if let Some(mut process) = self.processes.get_mut(&id) {
            debug!("Report Rotation1.{} of process {} (label='{}') as '{}'", property.dbus_name(), id, process.label, property);
            let report = match &instance {
                Some(segment) => &mut ContractInstance::lookup_or_insert(&mut process.instances, segment).rotation_report,
                None => &mut process.rotation_report,
            };
            report.apply(property);
            return Ok(());
        }
        let mut external = self.externals.get_mut(&id).ok_or(ProcessManagerError::NotFound(id))?;
        debug!(
            "Report Rotation1.{} of external process {} (label='{}') as '{}'",
            property.dbus_name(),
            id,
            external.label,
            property
        );
        let report = match &instance {
            Some(segment) => &mut ContractInstance::lookup_or_insert(&mut external.instances, segment).rotation_report,
            None => &mut external.rotation_report,
        };
        report.apply(property);
        Ok(())
    }

    /// Applies one reported `io.smearor.Style1` property to the
    /// process's live report mirror. Same semantics as
    /// [`Self::apply_rotation_report`].
    pub fn apply_style_report(&self, id: ProcessId, instance: Option<InstanceId>, property: StyleProperty) -> Result<(), ProcessManagerError> {
        if let Some(mut process) = self.processes.get_mut(&id) {
            debug!("Report Style1.{} of process {} (label='{}') as '{}'", property.dbus_name(), id, process.label, property);
            let report = match &instance {
                Some(segment) => &mut ContractInstance::lookup_or_insert(&mut process.instances, segment).style_report,
                None => &mut process.style_report,
            };
            report.apply(property);
            return Ok(());
        }
        let mut external = self.externals.get_mut(&id).ok_or(ProcessManagerError::NotFound(id))?;
        debug!(
            "Report Style1.{} of external process {} (label='{}') as '{}'",
            property.dbus_name(),
            id,
            external.label,
            property
        );
        let report = match &instance {
            Some(segment) => &mut ContractInstance::lookup_or_insert(&mut external.instances, segment).style_report,
            None => &mut external.style_report,
        };
        report.apply(property);
        Ok(())
    }

    /// Applies one reported `io.smearor.Surface1` property to the
    /// process's live report mirror. Same semantics as
    /// [`Self::apply_rotation_report`].
    pub fn apply_surface_report(&self, id: ProcessId, instance: Option<InstanceId>, property: SurfaceProperty) -> Result<(), ProcessManagerError> {
        if let Some(mut process) = self.processes.get_mut(&id) {
            debug!("Report Surface1.{} of process {} (label='{}') as '{}'", property.dbus_name(), id, process.label, property);
            let report = match &instance {
                Some(segment) => &mut ContractInstance::lookup_or_insert(&mut process.instances, segment).surface_report,
                None => &mut process.surface_report,
            };
            report.apply(property);
            return Ok(());
        }
        let mut external = self.externals.get_mut(&id).ok_or(ProcessManagerError::NotFound(id))?;
        debug!(
            "Report Surface1.{} of external process {} (label='{}') as '{}'",
            property.dbus_name(),
            id,
            external.label,
            property
        );
        let report = match &instance {
            Some(segment) => &mut ContractInstance::lookup_or_insert(&mut external.instances, segment).surface_report,
            None => &mut external.surface_report,
        };
        report.apply(property);
        Ok(())
    }

    /// Applies one reported `io.smearor.Presentation1` property to the
    /// process's live report mirror. Same semantics as
    /// [`Self::apply_rotation_report`].
    pub fn apply_presentation_report(&self, id: ProcessId, instance: Option<InstanceId>, property: PresentationProperty) -> Result<(), ProcessManagerError> {
        if let Some(mut process) = self.processes.get_mut(&id) {
            debug!(
                "Report Presentation1.{} of process {} (label='{}') as '{}'",
                property.dbus_name(),
                id,
                process.label,
                property
            );
            let report = match &instance {
                Some(segment) => &mut ContractInstance::lookup_or_insert(&mut process.instances, segment).presentation_report,
                None => &mut process.presentation_report,
            };
            report.apply(property);
            return Ok(());
        }
        let mut external = self.externals.get_mut(&id).ok_or(ProcessManagerError::NotFound(id))?;
        debug!(
            "Report Presentation1.{} of external process {} (label='{}') as '{}'",
            property.dbus_name(),
            id,
            external.label,
            property
        );
        let report = match &instance {
            Some(segment) => &mut ContractInstance::lookup_or_insert(&mut external.instances, segment).presentation_report,
            None => &mut external.presentation_report,
        };
        report.apply(property);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use process_manager_model::ProcessConfig;
    use process_manager_model::StdioConfig;

    #[test]
    fn test_rotation_injects_env_and_carries_into_restart() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("sh".to_string())
            .args(vec!["-c".to_string(), "sleep 10".to_string()])
            .rotation(Some(RotationConfig {
                rotation: Some(Rotation::from_degrees(90.0)),
                ..Default::default()
            }))
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let id = manager.start("rot-label", &config).unwrap();
        assert_eq!(manager.get_rotation(id), Some(Rotation::from_degrees(90.0)));
        assert_eq!(manager.get_info(id).unwrap().rotation, Some(Rotation::from_degrees(90.0)));

        // SetRotationProperty mutates the stored config - the new
        // incarnation inherits the updated value.
        manager.set_rotation_property(id, None, RotationProperty::Rotation(180.0)).unwrap();
        let new_id = manager.restart(id).unwrap();
        assert_eq!(manager.get_rotation(new_id), Some(Rotation::from_degrees(180.0)));
        manager.stop(new_id).unwrap();
    }

    #[test]
    fn test_set_rotation_label_and_not_found() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("sleep".to_string())
            .args(vec!["10".to_string()])
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let id = manager.start("group", &config).unwrap();
        assert!(manager.get_rotation(id).is_none());

        assert!(matches!(
            manager.set_rotation_property(ProcessId::new(999), None, RotationProperty::Rotation(45.0)),
            Err(ProcessManagerError::NotFound(_))
        ));
        assert!(
            manager
                .set_rotation_property_label("missing", None, RotationProperty::Rotation(45.0))
                .is_empty()
        );

        let updated = manager.set_rotation_property_label("group", None, RotationProperty::Rotation(45.0));
        assert_eq!(updated, vec![id]);
        assert_eq!(manager.get_rotation(id), Some(Rotation::from_degrees(45.0)));
        manager.stop(id).unwrap();
    }

    /// The optimistic write: `set_*_property` on an unseen instance
    /// grows `config.instances[i]` (desired state) and
    /// `info.instances[i]` (live view) and still replies `Ok` - the
    /// canonical slots stay untouched.
    #[test]
    fn set_instance_property_grows_config_and_live_instances() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("sleep".to_string())
            .args(vec!["10".to_string()])
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let id = manager.start("inst-label", &config).unwrap();
        let north = InstanceId::from_id("north").unwrap();

        manager
            .set_rotation_property(id, Some(north.clone()), RotationProperty::Rotation(90.0))
            .unwrap();
        let info = manager.get_info(id).unwrap();
        let north_config = info.config.instances.iter().find(|entry| entry.id == north).expect("desired instance");
        assert_eq!(north_config.rotation.as_ref().unwrap().rotation, Some(Rotation::from_degrees(90.0)));
        assert!(info.instances.iter().any(|entry| entry.id == north));
        // Canonical slots untouched.
        assert!(info.config.rotation.is_none());
        assert!(info.rotation.is_none());
        manager.stop(id).unwrap();
    }

    #[test]
    fn set_instance_property_label_reaches_every_labelled_process() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("sleep".to_string())
            .args(vec!["10".to_string()])
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let first = manager.start("group", &config).unwrap();
        let second = manager.start("group", &config).unwrap();
        let other = manager.start("elsewhere", &config).unwrap();
        let north = InstanceId::from_id("north").unwrap();

        let updated = manager.set_surface_property_label("group", Some(north.clone()), SurfaceProperty::Hidden(true));
        assert_eq!(updated.len(), 2);

        for id in [first, second] {
            let info = manager.get_info(id).unwrap();
            let entry = info.config.instances.iter().find(|entry| entry.id == north).expect("desired instance");
            assert_eq!(entry.surface.as_ref().unwrap().hidden, Some(true));
            assert!(info.instances.iter().any(|entry| entry.id == north));
            // Canonical slots untouched.
            assert!(info.config.surface.is_none());
        }
        // Processes outside the label stay untouched.
        let info = manager.get_info(other).unwrap();
        assert!(info.config.instances.is_empty());
        assert!(info.instances.is_empty());
        for id in [first, second, other] {
            manager.stop(id).unwrap();
        }
    }
}
