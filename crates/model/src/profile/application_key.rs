//! `ApplicationKey` - validated directory key grouping one
//! application's contract profiles.
//!
//! [`ContractProfile`]: crate::profile::ContractProfile

use super::InvalidProfileKeyError;
use crate::profile::ProfileName;
use serde::Deserialize;
use serde::Serialize;
use std::fmt;
use std::str::FromStr;

/// A validated application key for profile storage.
///
/// Profiles group under `profiles/<application>/<name>.json`; the key
/// is the owning application's [`crate::Label`] string and follows the
/// same filename rules as [`ProfileName`]: non-empty, at most 64
/// characters, no `/`, no leading `.`. Serialized as a bare string in
/// all formats.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
#[serde(transparent)]
#[must_use]
pub struct ApplicationKey(String);

impl ApplicationKey {
    /// Creates an `ApplicationKey` - rejects the same strings
    /// [`ProfileName`] rejects.
    pub fn new(key: impl Into<String>) -> Result<Self, InvalidProfileKeyError> {
        ProfileName::new(key).map(|name| Self(name.into_inner()))
    }

    /// Return the key as a `&str`.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Consume the `ApplicationKey` and return the inner `String`.
    pub fn into_inner(self) -> String {
        self.0
    }
}

impl AsRef<str> for ApplicationKey {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ApplicationKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for ApplicationKey {
    type Err = InvalidProfileKeyError;

    fn from_str(key: &str) -> Result<Self, Self::Err> {
        Self::new(key)
    }
}

impl TryFrom<String> for ApplicationKey {
    type Error = InvalidProfileKeyError;

    fn try_from(key: String) -> Result<Self, Self::Error> {
        Self::new(key)
    }
}

impl<'de> Deserialize<'de> for ApplicationKey {
    /// Wire-level validation - an invalid key is rejected at the
    /// deserialization boundary of every interface.
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        Self::new(String::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}

/// `ApplicationKey` crosses the D-Bus wire as a bare string (`s`).
#[cfg(feature = "zbus")]
impl zbus::Type for ApplicationKey {
    const SIGNATURE: &'static zbus::Signature = <String as zbus::Type>::SIGNATURE;
}

#[cfg(feature = "async-graphql")]
async_graphql::scalar!(ApplicationKey);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_labels_and_namespaces() {
        assert_eq!(ApplicationKey::new("dock").unwrap().as_str(), "dock");
        assert_eq!(ApplicationKey::new("app-launcher:dock").unwrap().as_str(), "app-launcher:dock");
    }

    #[test]
    fn rejects_path_segments() {
        assert_eq!(ApplicationKey::new(""), Err(InvalidProfileKeyError::Empty));
        assert_eq!(ApplicationKey::new("a/b"), Err(InvalidProfileKeyError::ContainsSeparator));
        assert_eq!(ApplicationKey::new(".hidden"), Err(InvalidProfileKeyError::LeadingDot));
    }
}
