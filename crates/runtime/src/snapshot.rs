use crate::SnapshotRevision;
use process_manager_model::ProcessInfo;

/// Point-in-time view of all managed processes.
///
/// Published on the runtime's `watch` channel whenever the process set or
/// a lifecycle state changes; interfaces read it for query-style requests
/// and [`crate::EngineHandle::watch_snapshot`] delivers change
/// notifications.
#[derive(Debug, Clone, Default)]
pub struct EngineSnapshot {
    /// All processes currently tracked by the engine.
    pub processes: Vec<ProcessInfo>,

    /// Monotonically increasing publication counter, bumped on every
    /// change.
    pub revision: SnapshotRevision,
}
