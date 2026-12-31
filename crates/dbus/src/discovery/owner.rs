//! `Owner` - who owns a bus name after pid resolution against the
//! engine snapshot: a known process (managed or adopted external) or
//! a foreign one up for adoption.

use process_manager_model::ProcessId;

/// Who owns a bus name after pid resolution against the snapshot.
pub(crate) enum Owner {
    /// Snapshot-known owner: `ProcessId` plus whether it is an
    /// adopted external (no write-back watchers, no restart).
    Known(ProcessId, bool),
    /// A pid with no snapshot entry - adoption candidate.
    Foreign(u32),
}
