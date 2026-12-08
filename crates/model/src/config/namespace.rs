//! `Namespace` - validated label namespace for consumer isolation.

use serde::Deserialize;
use serde::Serialize;
use std::fmt;
use std::str::FromStr;
use thiserror::Error;

/// Error returned when a namespace string is invalid.
#[derive(Debug, Error, PartialEq, Eq)]
#[must_use]
pub enum InvalidNamespaceError {
    /// The namespace is empty - absent scoping is expressed via `None`,
    /// not an empty string.
    #[error("namespace cannot be empty")]
    Empty,
    /// The namespace contains `:` - it would corrupt the
    /// `"<namespace>:<label>"` composition in [`Label::scoped`].
    ///
    /// [`Label::scoped`]: crate::Label::scoped
    #[error("namespace must not contain ':'")]
    ContainsSeparator,
}

/// A validated namespace for scoped process labels.
///
/// Namespaces isolate the process groups of independent consumers inside
/// the daemon's shared process table: [`Label::scoped`] composes
/// `"<namespace>:<label>"`, so a namespace can neither be empty nor
/// contain the `:` separator. Serialized as a bare string in all formats.
///
/// [`Label::scoped`]: crate::Label::scoped
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
#[serde(transparent)]
#[must_use]
pub struct Namespace(String);

impl Namespace {
    /// Creates a `Namespace` - rejects empty strings and `:`.
    pub fn new(namespace: impl Into<String>) -> Result<Self, InvalidNamespaceError> {
        let namespace = namespace.into();
        if namespace.is_empty() {
            return Err(InvalidNamespaceError::Empty);
        }
        if namespace.contains(':') {
            return Err(InvalidNamespaceError::ContainsSeparator);
        }
        Ok(Self(namespace))
    }

    /// Return the namespace as a `&str`.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Consume the `Namespace` and return the inner `String`.
    pub fn into_inner(self) -> String {
        self.0
    }
}

impl AsRef<str> for Namespace {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Namespace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for Namespace {
    type Err = InvalidNamespaceError;

    fn from_str(namespace: &str) -> Result<Self, Self::Err> {
        Self::new(namespace)
    }
}

impl TryFrom<String> for Namespace {
    type Error = InvalidNamespaceError;

    fn try_from(namespace: String) -> Result<Self, Self::Error> {
        Self::new(namespace)
    }
}

impl<'de> Deserialize<'de> for Namespace {
    /// Wire-level validation - an invalid namespace in `StartProcessArgs`
    /// is rejected at the deserialization boundary of every interface.
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        Self::new(String::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}

/// `Namespace` crosses the D-Bus wire as a bare string (`s`).
#[cfg(feature = "zbus")]
impl zbus::Type for Namespace {
    const SIGNATURE: &'static zbus::Signature = <String as zbus::Type>::SIGNATURE;
}

#[cfg(feature = "async-graphql")]
async_graphql::scalar!(Namespace);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_plain_namespaces() {
        let namespace = Namespace::new("app-launcher").unwrap();
        assert_eq!(namespace.as_str(), "app-launcher");
        assert_eq!("app-launcher".parse::<Namespace>().unwrap(), namespace);
    }

    #[test]
    fn rejects_empty_namespace() {
        assert_eq!(Namespace::new(""), Err(InvalidNamespaceError::Empty));
    }

    #[test]
    fn rejects_separator() {
        assert_eq!(Namespace::new("a:b"), Err(InvalidNamespaceError::ContainsSeparator));
    }

    #[test]
    fn deserialize_validates() {
        assert!(serde_json::from_str::<Namespace>("\"ok\"").is_ok());
        assert!(serde_json::from_str::<Namespace>("\"a:b\"").is_err());
        assert!(serde_json::from_str::<Namespace>("\"\"").is_err());
    }
}
