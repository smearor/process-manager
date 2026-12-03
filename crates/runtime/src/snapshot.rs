use process_manager_model::ProcessInfo;
use smearor_commons_daemon::DaemonSnapshot;

/// Point-in-time view of all managed processes — `state` carries the
/// tracked processes, `revision` the hub-managed publication counter.
///
/// Published on the runtime's `watch` channel whenever the process set or
/// a lifecycle state changes; interfaces read it for query-style requests
/// and [`crate::EngineHandle::watch_snapshot`] delivers change
/// notifications.
pub type EngineSnapshot = DaemonSnapshot<Vec<ProcessInfo>>;
