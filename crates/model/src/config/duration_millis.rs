//! Serde helpers for [`std::time::Duration`] fields stored as integer
//! milliseconds - keeps TOML/JSON configs writable
//! (`terminate_timeout = 2000` instead of a `{secs, nanos}` table).

use serde::Deserialize;
use serde::Deserializer;
use serde::Serializer;
use std::time::Duration;

/// Serializes a `Duration` as integer milliseconds, saturating at
/// `u64::MAX`.
pub(crate) fn serialize<S: Serializer>(duration: &Duration, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_u64(u64::try_from(duration.as_millis()).unwrap_or(u64::MAX))
}

/// Deserializes integer milliseconds into a `Duration`.
pub(crate) fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Duration, D::Error> {
    Ok(Duration::from_millis(u64::deserialize(deserializer)?))
}
