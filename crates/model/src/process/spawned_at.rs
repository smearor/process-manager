use serde::Deserialize;
use serde::Serialize;
use std::fmt;
use std::time::Duration;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;

/// Wall-clock spawn timestamp of a managed process, as epoch
/// milliseconds.
///
/// [`std::time::Instant`] would be the natural engine type but cannot
/// cross process boundaries - remote interfaces need an absolute,
/// serializable instant so clients can derive uptime (`now - spawned`)
/// and sort by recency without extra round-trips.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[must_use]
pub struct SpawnedAt(u64);

impl SpawnedAt {
    /// Creates a timestamp from raw epoch milliseconds.
    pub fn new(value: u64) -> Self {
        Self(value)
    }

    /// The current wall clock as `SpawnedAt`; `0` when the system
    /// clock sits before the epoch (then `elapsed()` returns `None`).
    pub fn now() -> Self {
        Self(SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0))
    }

    /// The raw epoch milliseconds.
    pub fn raw(self) -> u64 {
        self.0
    }

    /// Time elapsed since this timestamp - the process uptime.
    /// `None` when the system clock sits before the timestamp.
    pub fn elapsed(self) -> Option<Duration> {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()
            .and_then(|now| now.as_millis().checked_sub(self.0 as u128))
            .map(|millis| Duration::from_millis(millis as u64))
    }
}

impl From<u64> for SpawnedAt {
    fn from(value: u64) -> Self {
        Self(value)
    }
}

impl fmt::Display for SpawnedAt {
    /// Prints the raw epoch milliseconds.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(feature = "async-graphql")]
async_graphql::scalar!(SpawnedAt);

/// `SpawnedAt` crosses the D-Bus wire as a bare `u64` (`t`) - the
/// newtype is wire-transparent.
#[cfg(feature = "zbus")]
impl zbus::Type for SpawnedAt {
    const SIGNATURE: &'static zbus::Signature = <u64 as zbus::Type>::SIGNATURE;
}
