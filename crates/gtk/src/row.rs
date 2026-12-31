//! `ProcessRow` - the display-ready snapshot of a process; rows are
//! wrapped in `glib::BoxedAnyObject` inside the `gio::ListStore`, so
//! no GObject subclassing is needed.

use process_manager_model::ProcessInfo;
use std::collections::BTreeMap;
use std::path::Path;

/// One row of the process list - plain data, wrapped by
/// [`gtk4::glib::BoxedAnyObject`] for the column model.
#[derive(Debug)]
pub struct ProcessRow {
    /// The manager-assigned process id.
    pub id: u64,
    /// The OS pid.
    pub pid: u32,
    /// Grouping label.
    pub label: String,
    /// The configured command verbatim (name or absolute path).
    pub command: String,
    /// The executable name - `command`'s last path segment.
    pub program: String,
    /// The configured working directory, if any.
    pub working_dir: Option<String>,
    /// The configured extra environment, sorted by name.
    pub env: BTreeMap<String, String>,
    /// Lifecycle state wire name (`RUNNING`, ...).
    pub state: String,
    /// Spawn time as epoch milliseconds; `None` while waiting on
    /// dependencies (uptime renders as the waiting hint).
    pub spawned_at: Option<u64>,
    /// Consecutive restart count.
    pub restarts: u32,
    /// CPU utilization in percent of one core - `None` until the
    /// second `UiMsg::Metrics` sample lands (first has no delta).
    pub cpu_percent: Option<f64>,
    /// Proportional set size in bytes - `None` until a metrics
    /// sample lands.
    pub pss_bytes: Option<u64>,
    /// `true` for a D-Bus-adopted process the manager did not spawn -
    /// marks the label and gates the restart action.
    pub external: bool,
    /// The well-known bus name an external was discovered under.
    pub bus_name: Option<String>,
}

impl From<&ProcessInfo> for ProcessRow {
    /// Extracts the display fields - `state` keeps its wire name.
    fn from(info: &ProcessInfo) -> Self {
        Self {
            id: info.id.raw(),
            pid: info.pid,
            label: info.label.as_str().to_string(),
            command: info.program_name.clone(),
            program: executable_name(&info.program_name),
            working_dir: info.config.working_dir.as_ref().map(|dir| dir.display().to_string()),
            env: info.config.env.iter().map(|(name, value)| (name.clone(), value.clone())).collect(),
            state: wire_name(&info.state),
            spawned_at: info.spawned_at.map(|spawned| spawned.raw()),
            restarts: info.restart_count,
            cpu_percent: None,
            pss_bytes: None,
            external: info.external,
            bus_name: info.bus_name.as_ref().map(|name| name.as_str().to_string()),
        }
    }
}

/// The executable name of a configured command - the last path
/// segment (`/usr/bin/foo` -> `foo`); a bare command name passes
/// through unchanged.
fn executable_name(command: &str) -> String {
    Path::new(command)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| command.to_string())
}

/// Wire name of a serde enum value for display (`Signal::Sigterm` →
/// `"SIGTERM"`).
pub fn wire_name<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default()
}
