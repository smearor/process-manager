//! `BusName` - a D-Bus well-known name (`io.smearor.NewsFlash`) a
//! process owns on the session bus; adoption records it for display
//! and release tracking.

use serde::Deserialize;
use serde::Serialize;
use std::fmt;

/// A D-Bus well-known name owned by a process.
///
/// Carried on `ProcessInfo` so clients can show where an external
/// process was discovered; the engine tracks the full set of names an
/// adopted process holds. Serialized as a bare string in all formats
/// via `#[serde(transparent)]` - the wire keeps plain strings, so
/// daemons and clients of either type stay compatible.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
#[serde(transparent)]
#[must_use]
pub struct BusName(String);

impl BusName {
    /// Create a new `BusName` from any string-like input.
    pub fn new(bus_name: impl Into<String>) -> Self {
        Self(bus_name.into())
    }

    /// Return the bus name as a `&str`.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Consume the `BusName` and return the inner `String`.
    pub fn into_inner(self) -> String {
        self.0
    }
}

impl From<String> for BusName {
    fn from(bus_name: String) -> Self {
        Self(bus_name)
    }
}

impl From<&str> for BusName {
    fn from(bus_name: &str) -> Self {
        Self(bus_name.to_string())
    }
}

impl From<&String> for BusName {
    fn from(bus_name: &String) -> Self {
        Self(bus_name.clone())
    }
}

impl AsRef<str> for BusName {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for BusName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(feature = "async-graphql")]
async_graphql::scalar!(BusName);
