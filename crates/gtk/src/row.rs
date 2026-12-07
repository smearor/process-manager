//! `ProcessRow` - the display-ready snapshot of a process; rows are
//! wrapped in `glib::BoxedAnyObject` inside the `gio::ListStore`, so
//! no GObject subclassing is needed.

use process_manager_model::ProcessInfo;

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
    /// Program name.
    pub program: String,
    /// Lifecycle state wire name (`RUNNING`, ...).
    pub state: String,
    /// Spawn time as epoch milliseconds; `None` while waiting on
    /// dependencies (uptime renders as the waiting hint).
    pub spawned_at: Option<u64>,
    /// Consecutive restart count.
    pub restarts: u32,
}

impl From<&ProcessInfo> for ProcessRow {
    /// Extracts the display fields - `state` keeps its wire name.
    fn from(info: &ProcessInfo) -> Self {
        Self {
            id: info.id.raw(),
            pid: info.pid,
            label: info.label.as_str().to_string(),
            program: info.program_name.clone(),
            state: wire_name(&info.state),
            spawned_at: info.spawned_at.map(|spawned| spawned.raw()),
            restarts: info.restart_count,
        }
    }
}

/// Wire name of a serde enum value for display (`Signal::Sigterm` →
/// `"SIGTERM"`).
pub fn wire_name<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default()
}
