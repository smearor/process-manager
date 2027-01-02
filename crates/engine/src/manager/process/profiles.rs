//! Contract profiles - spawn-time resolution of
//! `config.contract_profile` into the four `*Config` sections and the
//! `apply_profile` write-back through the existing
//! `set_*_property` funnel.

use super::ProcessManager;
use crate::manager::ProcessManagerError;
use process_manager_model::ApplicationKey;
use process_manager_model::ContractProfile;
use process_manager_model::ContractProperty;
use process_manager_model::Label;
use process_manager_model::ProcessConfig;
use process_manager_model::ProcessId;
use tracing::debug;
use tracing::warn;

impl ProcessManager {
    /// Resolves `config.contract_profile`: loads the profile stored
    /// under `label` and merges it into a copy of `config` - explicit
    /// config fields win over profile values, profile values fill
    /// `None` fields. A missing store, an unresolvable label key, a
    /// missing profile or a store error all degrade to a warning and
    /// the unmodified config - spawning never blocks on profiles.
    pub(super) fn resolve_contract_profile(&self, label: &Label, config: &ProcessConfig) -> ProcessConfig {
        let mut resolved = config.clone();
        let Some(name) = &config.contract_profile else {
            return resolved;
        };
        let Some(store) = &self.profile_store else {
            warn!("process config requests contract profile '{name}', but no profile store is configured - spawning without");
            return resolved;
        };
        let application = match ApplicationKey::new(label.as_str()) {
            Ok(application) => application,
            Err(error) => {
                warn!("label '{label}' cannot name a profile directory: {error} - spawning without profile");
                return resolved;
            }
        };
        match store.load(&application, name) {
            Ok(Some(profile)) => {
                debug!("merging contract profile '{name}' of application '{application}' into spawn config");
                profile.merge_into(&mut resolved);
            }
            Ok(None) => warn!("contract profile '{name}' for application '{application}' not found - spawning without"),
            Err(error) => warn!("cannot load contract profile '{name}' for application '{application}': {error} - spawning without"),
        }
        resolved
    }

    /// Applies `profile` to process `id` through the `set_*_property`
    /// path - each profile property merges into the stored desired
    /// config exactly like an individual setter call. Best-effort per
    /// property: the returned vector is the properties that merged;
    /// `NotFound` only surfaces when `id` is unmanaged at all.
    pub fn apply_profile(&self, id: ProcessId, profile: &ContractProfile) -> Result<Vec<ContractProperty>, ProcessManagerError> {
        if !self.processes.contains_key(&id) && !self.externals.contains_key(&id) {
            return Err(ProcessManagerError::NotFound(id));
        }
        let mut applied = Vec::new();
        for property in profile.properties() {
            let result = match &property {
                ContractProperty::Rotation(property) => self.set_rotation_property(id, None, property.clone()),
                ContractProperty::Surface(property) => self.set_surface_property(id, None, property.clone()),
                ContractProperty::Style(property) => self.set_style_property(id, None, property.clone()),
                ContractProperty::Presentation(property) => self.set_presentation_property(id, None, property.clone()),
            };
            if result.is_ok() {
                applied.push(property);
            }
        }
        Ok(applied)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::ContractProfileStore;
    use process_manager_model::ProfileName;
    use process_manager_model::ProfileVersion;
    use process_manager_model::StdioConfig;
    use smearor_commons_geometry::Rotation;
    use smearor_rotation_model::RotationConfig;
    use smearor_rotation_model::RotationProperty;
    use smearor_translucency_model::SurfaceConfig;
    use smearor_translucency_model::SurfaceProperty;

    /// A manager with a tempdir-backed profile store.
    fn manager() -> (tempfile::TempDir, ProcessManager) {
        let dir = tempfile::tempdir().unwrap();
        let mut manager = ProcessManager::new();
        manager.set_profile_store(ContractProfileStore::new(dir.path().join("profiles")));
        (dir, manager)
    }

    /// The `tabletop` profile stored under the `dock` application.
    fn tabletop() -> ContractProfile {
        ContractProfile {
            version: ProfileVersion::V1,
            application: ApplicationKey::new("dock").unwrap(),
            name: ProfileName::new("tabletop").unwrap(),
            rotation: Some(RotationConfig {
                rotation: Some(Rotation::from_degrees(90.0)),
                fill: Some(true),
                ..Default::default()
            }),
            surface: Some(SurfaceConfig {
                click_through: Some(true),
                ..Default::default()
            }),
            style: None,
            presentation: None,
        }
    }

    /// Spawn resolution merges the stored profile under the
    /// process's label - explicit config fields win over profile
    /// values, `None` fields adopt them.
    #[test]
    fn resolve_fills_none_fields_and_keeps_explicit() {
        let (_dir, manager) = manager();
        manager.profiles().unwrap().save(&tabletop()).unwrap();
        let config = ProcessConfig::builder()
            .command("app".to_string())
            .rotation(Some(RotationConfig {
                rotation: Some(Rotation::from_degrees(180.0)),
                ..Default::default()
            }))
            .contract_profile(Some(ProfileName::new("tabletop").unwrap()))
            .build();

        let resolved = manager.resolve_contract_profile(&Label::new("dock"), &config);
        let rotation = resolved.rotation.as_ref().unwrap();
        assert_eq!(rotation.rotation, Some(Rotation::from_degrees(180.0)));
        assert_eq!(rotation.fill, Some(true));
        assert_eq!(resolved.surface.as_ref().unwrap().click_through, Some(true));
        // The marker survives as provenance.
        assert_eq!(resolved.contract_profile, config.contract_profile);
    }

    /// A missing profile degrades to a warning - the config passes
    /// through untouched.
    #[test]
    fn resolve_missing_profile_keeps_config() {
        let (_dir, manager) = manager();
        let config = ProcessConfig::builder()
            .command("app".to_string())
            .contract_profile(Some(ProfileName::new("nonexistent").unwrap()))
            .build();
        let resolved = manager.resolve_contract_profile(&Label::new("dock"), &config);
        assert!(resolved.rotation.is_none());
        assert_eq!(resolved.command, "app");
    }

    /// `apply_profile` rides the `set_*_property` funnel - the merged
    /// values land in the stored config exactly like individual
    /// setter calls; unknown ids surface `NotFound`.
    #[test]
    fn apply_profile_rides_the_setter_funnel() {
        let (_dir, manager) = manager();
        let config = ProcessConfig::builder()
            .command("sh".to_string())
            .args(vec!["-c".to_string(), "sleep 10".to_string()])
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let id = manager.start("dock", &config).unwrap();

        let applied = manager.apply_profile(id, &tabletop()).unwrap();
        assert!(applied.contains(&ContractProperty::Rotation(RotationProperty::Rotation(90.0))));
        assert!(applied.contains(&ContractProperty::Rotation(RotationProperty::Fill(true))));
        assert!(applied.contains(&ContractProperty::Surface(SurfaceProperty::ClickThrough(true))));
        assert_eq!(manager.get_rotation(id), Some(Rotation::from_degrees(90.0)));
        assert_eq!(manager.get_info(id).unwrap().config.surface.as_ref().unwrap().click_through, Some(true));

        assert!(matches!(manager.apply_profile(ProcessId::new(999), &tabletop()), Err(ProcessManagerError::NotFound(_))));
        manager.stop(id).unwrap();
    }
}
