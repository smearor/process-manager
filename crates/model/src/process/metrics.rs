//! `ProcessMetrics` - a live utilization sample of a managed process.

use serde::Deserialize;
use serde::Serialize;

/// One `/proc/<pid>` utilization sample, carried per process by
/// [`crate::process::DomainEvent::Metrics`] emissions.
///
/// Volatile by design - it never joins the snapshot fingerprint and
/// stays off `ProcessInfo`; consumers needing the latest values
/// subscribe to the event stream.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::SimpleObject))]
pub struct ProcessMetrics {
    /// CPU utilization in percent of one core - `100 × Δprocess_time /
    /// Δwall_time` since the previous sample (top-style, so
    /// multithreaded processes can exceed 100). `None` before the
    /// second sample and for processes without a readable `/proc`
    /// entry (waiting, restarting, gone).
    pub cpu_percent: Option<f64>,

    /// Resident set size in bytes - physical memory only, swapped
    /// pages excluded. `None` under the same conditions as
    /// `cpu_percent`.
    pub rss_bytes: Option<u64>,
}
