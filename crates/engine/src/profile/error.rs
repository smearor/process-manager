//! `ProfileStoreError` - failures of the [`ContractProfileStore`]
//! filesystem operations.
//!
//! [`ContractProfileStore`]: crate::profile::ContractProfileStore

use process_manager_model::ApplicationKey;
use process_manager_model::InvalidProfileKeyError;
use process_manager_model::ProfileName;
use std::path::PathBuf;
use thiserror::Error;

/// Error returned by [`crate::profile::ContractProfileStore`]
/// operations.
#[derive(Debug, Error)]
#[must_use]
pub enum ProfileStoreError {
    /// A filesystem operation on `path` failed.
    #[error("profile store I/O at {}: {source}", path.display())]
    Io {
        /// The file or directory the operation touched.
        path: PathBuf,
        /// The underlying I/O error.
        source: std::io::Error,
    },
    /// The profile file exists but is not decodable JSON.
    #[error("contract profile at {} is corrupt: {source}", path.display())]
    Corrupt {
        /// The offending profile file.
        path: PathBuf,
        /// The JSON decoding error.
        source: serde_json::Error,
    },
    /// The profile file declares a schema `version` this implementation
    /// does not understand - forward compatibility is opt-out, never
    /// guessed.
    #[error("contract profile at {} has unsupported version {version}", path.display())]
    UnsupportedVersion {
        /// The profile file.
        path: PathBuf,
        /// The version the file declares.
        version: u32,
    },
    /// No profile with `name` exists under `application`.
    #[error("no contract profile '{name}' for application '{application}'")]
    NotFound {
        /// The application directory the store searched.
        application: ApplicationKey,
        /// The missing profile's name.
        name: ProfileName,
    },
    /// A label or name could not be a profile path segment.
    #[error("invalid profile key: {0}")]
    InvalidKey(#[from] InvalidProfileKeyError),
}
