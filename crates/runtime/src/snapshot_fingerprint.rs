//! `SnapshotFingerprint` - the per-process value diffed between two
//! published snapshots to decide whether the process table changed.

use process_manager_model::ProcessInfo;
use process_manager_model::ProcessState;
use process_manager_model::Rotation;

/// The fields of a [`ProcessInfo`] the runtime watches for changes.
///
/// Compared per `ProcessId` between snapshot polls: a differing
/// fingerprint republishes the snapshot, `state` additionally drives
/// transition-event derivation. `rotation` participates so a
/// `SetRotation` mutation refreshes `ListProcesses` consumers even
/// though it produces no lifecycle transition.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SnapshotFingerprint {
    /// The process's lifecycle state.
    pub state: ProcessState,
    /// The process's current view orientation.
    pub rotation: Option<Rotation>,
}

impl From<&ProcessInfo> for SnapshotFingerprint {
    fn from(info: &ProcessInfo) -> Self {
        Self {
            state: info.state,
            rotation: info.rotation,
        }
    }
}
