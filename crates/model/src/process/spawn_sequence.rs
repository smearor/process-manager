use serde::Deserialize;
use serde::Serialize;
use std::fmt;

/// Monotonically increasing spawn order counter of a managed process.
///
/// Assigned from `ProcessManager`'s atomic counter on every spawn; the
/// `RestForOne` supervisor strategy uses it to determine start order
/// when selecting cascade targets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[must_use]
pub struct SpawnSequence(u64);

impl SpawnSequence {
    /// Creates a sequence value with the given raw counter.
    pub fn new(value: u64) -> Self {
        Self(value)
    }

    /// The raw counter value.
    pub fn raw(self) -> u64 {
        self.0
    }
}

impl From<u64> for SpawnSequence {
    fn from(value: u64) -> Self {
        Self(value)
    }
}

impl fmt::Display for SpawnSequence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(feature = "async-graphql")]
async_graphql::scalar!(SpawnSequence);
