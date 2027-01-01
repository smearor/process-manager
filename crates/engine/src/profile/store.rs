//! `ContractProfileStore` - JSON file persistence for
//! [`ContractProfile`]s under `<root>/<application>/<name>.json`.

use crate::profile::ProfileStoreError;
use process_manager_model::ApplicationKey;
use process_manager_model::ContractProfile;
use process_manager_model::ProfileName;
use std::path::Path;
use std::path::PathBuf;
use tracing::warn;

/// Filesystem store for contract profiles.
///
/// Layout: `<root>/<application>/<name>.json`. Writes are atomic
/// (temporary file + rename); `list` skips files it cannot decode or
/// whose `version` is unsupported instead of guessing at their layout.
/// The root is injected - the daemon resolves it to
/// `$XDG_CONFIG_HOME/process-manager/profiles`, tests to a tempdir.
#[derive(Debug, Clone)]
#[must_use]
pub struct ContractProfileStore {
    root: PathBuf,
}

impl ContractProfileStore {
    /// The profile file's extension.
    const EXTENSION: &'static str = "json";

    /// Creates a store rooted at `root` - the directory is created
    /// lazily by [`Self::save`].
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// `<root>/<application>/<name>.json`.
    fn path(&self, application: &ApplicationKey, name: &ProfileName) -> PathBuf {
        self.root.join(application.as_str()).join(format!("{}.{}", name.as_str(), Self::EXTENSION))
    }

    /// Persists `profile` as `<root>/<application>/<name>.json` -
    /// atomically: the payload lands in a temporary sibling file that is
    /// renamed over the target, so a crash mid-write never leaves a
    /// truncated profile.
    pub fn save(&self, profile: &ContractProfile) -> Result<(), ProfileStoreError> {
        let path = self.path(&profile.application, &profile.name);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|source| ProfileStoreError::Io {
                path: dir.to_path_buf(),
                source,
            })?;
        }
        let payload = serde_json::to_string_pretty(profile).map_err(|source| ProfileStoreError::Corrupt { path: path.clone(), source })?;
        let temporary = path.with_extension(format!("{}.tmp", Self::EXTENSION));
        std::fs::write(&temporary, payload).map_err(|source| ProfileStoreError::Io {
            path: temporary.clone(),
            source,
        })?;
        std::fs::rename(&temporary, &path).map_err(|source| ProfileStoreError::Io { path: path.clone(), source })?;
        Ok(())
    }

    /// Loads the profile `<root>/<application>/<name>.json` - `None`
    /// when the file does not exist; corrupt JSON and unsupported
    /// `version`s surface as errors (an explicitly named profile is
    /// never silently ignored).
    pub fn load(&self, application: &ApplicationKey, name: &ProfileName) -> Result<Option<ContractProfile>, ProfileStoreError> {
        let path = self.path(application, name);
        if !path.exists() {
            return Ok(None);
        }
        self.read(&path).map(Some)
    }

    /// Reads `path` - decode + version gate shared by `load`/`list`.
    fn read(&self, path: &Path) -> Result<ContractProfile, ProfileStoreError> {
        let contents = std::fs::read_to_string(path).map_err(|source| ProfileStoreError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        let profile: ContractProfile = serde_json::from_str(&contents).map_err(|source| ProfileStoreError::Corrupt {
            path: path.to_path_buf(),
            source,
        })?;
        if !profile.version.is_supported() {
            return Err(ProfileStoreError::UnsupportedVersion {
                path: path.to_path_buf(),
                version: profile.version.get(),
            });
        }
        Ok(profile)
    }

    /// Every decodable, supported profile under `<application>` -
    /// corrupt files, unsupported versions and stray `.tmp` siblings
    /// are skipped with a warning, never abort the listing.
    pub fn list(&self, application: &ApplicationKey) -> Vec<ContractProfile> {
        let dir = self.root.join(application.as_str());
        let Ok(entries) = std::fs::read_dir(&dir) else {
            return Vec::new();
        };
        let mut profiles = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|extension| extension.to_str()) != Some(Self::EXTENSION) {
                continue;
            }
            match self.read(&path) {
                Ok(profile) => profiles.push(profile),
                Err(error) => warn!("skipping {}: {error}", path.display()),
            }
        }
        profiles.sort_by(|left, right| left.name.cmp(&right.name));
        profiles
    }

    /// Removes `<root>/<application>/<name>.json` - `true` when a file
    /// was deleted, `false` when none existed.
    pub fn delete(&self, application: &ApplicationKey, name: &ProfileName) -> Result<bool, ProfileStoreError> {
        let path = self.path(application, name);
        if !path.exists() {
            return Ok(false);
        }
        std::fs::remove_file(&path).map_err(|source| ProfileStoreError::Io { path: path.clone(), source })?;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use process_manager_model::ProfileVersion;
    use smearor_rotation_model::RotationConfig;

    fn store() -> (tempfile::TempDir, ContractProfileStore) {
        let dir = tempfile::tempdir().unwrap();
        let store = ContractProfileStore::new(dir.path().join("profiles"));
        (dir, store)
    }

    fn profile(name: &str) -> ContractProfile {
        ContractProfile {
            version: ProfileVersion::V1,
            application: ApplicationKey::new("dock").unwrap(),
            name: ProfileName::new(name).unwrap(),
            rotation: Some(RotationConfig::default()),
            surface: None,
            style: None,
            presentation: None,
        }
    }

    #[test]
    fn save_load_list_delete_roundtrip() {
        let (_dir, store) = store();
        let application = ApplicationKey::new("dock").unwrap();
        store.save(&profile("tabletop")).unwrap();
        store.save(&profile("presentation")).unwrap();

        assert_eq!(store.load(&application, &ProfileName::new("tabletop").unwrap()).unwrap(), Some(profile("tabletop")));
        assert_eq!(store.load(&application, &ProfileName::new("missing").unwrap()).unwrap(), None);
        assert_eq!(store.list(&application).len(), 2);
        assert!(store.list(&ApplicationKey::new("other").unwrap()).is_empty());

        assert!(store.delete(&application, &ProfileName::new("tabletop").unwrap()).unwrap());
        assert!(!store.delete(&application, &ProfileName::new("tabletop").unwrap()).unwrap());
        assert_eq!(store.list(&application).len(), 1);
    }

    #[test]
    fn list_skips_corrupt_and_unsupported_files() {
        let (_dir, store) = store();
        let application = ApplicationKey::new("dock").unwrap();
        let dir = _dir.path().join("profiles/dock");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("corrupt.json"), "{ not json").unwrap();
        std::fs::write(dir.join("future.json"), r#"{"version":2,"application":"dock","name":"future"}"#).unwrap();
        std::fs::write(dir.join("leftover.json.tmp"), "{}").unwrap();
        store.save(&profile("ok")).unwrap();

        let names: Vec<String> = store.list(&application).iter().map(|profile| profile.name.to_string()).collect();
        assert_eq!(names, vec!["ok".to_string()]);
    }

    #[test]
    fn load_reports_unsupported_version() {
        let (_dir, store) = store();
        let application = ApplicationKey::new("dock").unwrap();
        let dir = _dir.path().join("profiles/dock");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("future.json"), r#"{"version":2,"application":"dock","name":"future"}"#).unwrap();

        assert!(matches!(
            store.load(&application, &ProfileName::new("future").unwrap()),
            Err(ProfileStoreError::UnsupportedVersion { .. })
        ));
    }
}
