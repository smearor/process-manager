//! Contract profiles - named snapshots of the four writable
//! `io.smearor.*` config sections (`RotationConfig`, `SurfaceConfig`,
//! `StyleConfig`, `PresentationConfig`), stored per application and
//! applied through the existing `set_*_property` funnel or resolved
//! into a spawn's [`crate::ProcessConfig`].
//!
//! Profiles persist under
//! `$XDG_CONFIG_HOME/process-manager/profiles/<application>/<name>.json`;
//! the daemon's [`process_manager_engine::ContractProfileStore`] owns
//! the filesystem side - this module carries the wire types.

mod application_key;
mod contract_profile;
mod contract_property;
mod name;
mod version;

pub use application_key::ApplicationKey;
pub use contract_profile::ContractProfile;
pub use contract_property::ContractProperty;
pub use name::ProfileName;
pub use version::ProfileVersion;

use thiserror::Error;

/// Error returned when a [`ProfileName`] or [`ApplicationKey`] string
/// cannot be a profile path segment.
#[derive(Debug, Error, PartialEq, Eq)]
#[must_use]
pub enum InvalidProfileKeyError {
    /// The key is empty - absence is expressed via `None`, not `""`.
    #[error("profile key cannot be empty")]
    Empty,
    /// The key exceeds 64 characters - profile paths stay bounded.
    #[error("profile key exceeds 64 characters")]
    TooLong,
    /// The key contains `/` - it must stay a single path segment.
    #[error("profile key must not contain '/'")]
    ContainsSeparator,
    /// The key starts with `.` - hidden files are not profiles.
    #[error("profile key must not start with '.'")]
    LeadingDot,
}
