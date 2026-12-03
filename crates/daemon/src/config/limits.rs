use serde::Deserialize;
use serde::Serialize;

/// Resource limits for the managed process set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LimitsConfig {
    /// Maximum number of managed processes.
    ///
    /// `None` (absent in TOML) disables the limit; `Some(0)` allows no
    /// processes at all. Enforced when the interface servers land.
    pub max_processes: Option<usize>,
}
