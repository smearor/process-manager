//! `ProfileVersion` - the on-disk schema version of a
//! [`ContractProfile`] file.
//!
//! [`ContractProfile`]: crate::profile::ContractProfile

use serde::Deserialize;
use serde::Serialize;
use std::fmt;

/// The schema version of a serialized [`ContractProfile`].
///
/// Stored as a plain integer (`"version": 1`); the store skips files
/// whose version it does not understand instead of guessing at their
/// layout.
///
/// [`ContractProfile`]: crate::profile::ContractProfile
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
#[serde(transparent)]
#[must_use]
pub struct ProfileVersion(u32);

impl ProfileVersion {
    /// The layout version this implementation reads and writes.
    pub const V1: Self = Self(1);

    /// The version this process writes - always [`Self::V1`] for now.
    pub fn current() -> Self {
        Self::V1
    }

    /// Whether this implementation can interpret the version.
    pub fn is_supported(&self) -> bool {
        *self == Self::V1
    }

    /// The raw version number.
    pub fn get(&self) -> u32 {
        self.0
    }
}

impl Default for ProfileVersion {
    fn default() -> Self {
        Self::V1
    }
}

impl fmt::Display for ProfileVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_is_v1_and_supported() {
        assert_eq!(ProfileVersion::current(), ProfileVersion::V1);
        assert!(ProfileVersion::current().is_supported());
        assert_eq!(ProfileVersion::current().get(), 1);
    }

    #[test]
    fn serializes_as_bare_number() {
        assert_eq!(serde_json::to_string(&ProfileVersion::V1).unwrap(), "1");
    }
}
