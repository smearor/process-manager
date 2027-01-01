//! `ProfileName` - validated name of a [`ContractProfile`] within one
//! application.
//!
//! [`ContractProfile`]: crate::profile::ContractProfile

use super::InvalidProfileKeyError;
use serde::Deserialize;
use serde::Serialize;
use std::fmt;
use std::str::FromStr;

/// A validated contract-profile name.
///
/// The name becomes the profile file's stem
/// (`profiles/<application>/<name>.json`), so it must stay a single
/// filename-safe segment: non-empty, at most 64 characters, no `/`, no
/// leading `.`. Serialized as a bare string in all formats.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
#[serde(transparent)]
#[must_use]
pub struct ProfileName(String);

impl ProfileName {
    /// Maximum length of a profile name in characters.
    pub const MAX_LEN: usize = 64;

    /// Creates a `ProfileName` - rejects empty, overlong, `/`- or
    /// leading-`.`-carrying strings.
    pub fn new(name: impl Into<String>) -> Result<Self, InvalidProfileKeyError> {
        let name = name.into();
        if name.is_empty() {
            return Err(InvalidProfileKeyError::Empty);
        }
        if name.chars().count() > Self::MAX_LEN {
            return Err(InvalidProfileKeyError::TooLong);
        }
        if name.contains('/') {
            return Err(InvalidProfileKeyError::ContainsSeparator);
        }
        if name.starts_with('.') {
            return Err(InvalidProfileKeyError::LeadingDot);
        }
        Ok(Self(name))
    }

    /// Return the name as a `&str`.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Consume the `ProfileName` and return the inner `String`.
    pub fn into_inner(self) -> String {
        self.0
    }
}

impl AsRef<str> for ProfileName {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ProfileName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for ProfileName {
    type Err = InvalidProfileKeyError;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::new(name)
    }
}

impl TryFrom<String> for ProfileName {
    type Error = InvalidProfileKeyError;

    fn try_from(name: String) -> Result<Self, Self::Error> {
        Self::new(name)
    }
}

impl<'de> Deserialize<'de> for ProfileName {
    /// Wire-level validation - an invalid profile name in
    /// `StartProcessArgs` is rejected at the deserialization boundary
    /// of every interface.
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        Self::new(String::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}

/// `ProfileName` crosses the D-Bus wire as a bare string (`s`).
#[cfg(feature = "zbus")]
impl zbus::Type for ProfileName {
    const SIGNATURE: &'static zbus::Signature = <String as zbus::Type>::SIGNATURE;
}

#[cfg(feature = "async-graphql")]
async_graphql::scalar!(ProfileName);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_plain_names() {
        let name = ProfileName::new("tabletop-dark").unwrap();
        assert_eq!(name.as_str(), "tabletop-dark");
        assert_eq!("tabletop-dark".parse::<ProfileName>().unwrap(), name);
    }

    #[test]
    fn rejects_path_segments() {
        assert_eq!(ProfileName::new(""), Err(InvalidProfileKeyError::Empty));
        assert_eq!(ProfileName::new("a/b"), Err(InvalidProfileKeyError::ContainsSeparator));
        assert_eq!(ProfileName::new(".hidden"), Err(InvalidProfileKeyError::LeadingDot));
        assert_eq!(ProfileName::new("x".repeat(65)), Err(InvalidProfileKeyError::TooLong));
    }

    #[test]
    fn deserialize_validates() {
        assert!(serde_json::from_str::<ProfileName>("\"ok\"").is_ok());
        assert!(serde_json::from_str::<ProfileName>("\"a/b\"").is_err());
        assert!(serde_json::from_str::<ProfileName>("\"\"").is_err());
    }
}
