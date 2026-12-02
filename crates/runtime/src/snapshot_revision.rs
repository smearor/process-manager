use serde::Deserialize;
use serde::Serialize;
use std::fmt;

/// Monotonically increasing publication counter of an [`crate::EngineSnapshot`].
///
/// Bumped on every published change; consumers use it to detect missed
/// updates or order snapshots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[must_use]
pub struct SnapshotRevision(u64);

impl SnapshotRevision {
    /// The initial revision of a fresh snapshot.
    pub const ZERO: Self = Self(0);

    /// Creates a revision with the given raw value.
    pub fn new(value: u64) -> Self {
        Self(value)
    }

    /// The raw counter value.
    pub fn raw(&self) -> u64 {
        self.0
    }

    /// The next revision - bumped on every published snapshot change.
    pub fn next(self) -> Self {
        Self(self.0.saturating_add(1))
    }
}

impl From<u64> for SnapshotRevision {
    fn from(value: u64) -> Self {
        Self(value)
    }
}

impl fmt::Display for SnapshotRevision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_increments_monotonically() {
        let revision = SnapshotRevision::ZERO;
        assert_eq!(revision.next().raw(), 1);
        assert_eq!(revision.next().next().raw(), 2);
    }

    #[test]
    fn next_saturates_at_max() {
        let revision = SnapshotRevision::new(u64::MAX);
        assert_eq!(revision.next(), revision);
    }
}
