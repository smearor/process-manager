//! `ActionDone` - which action a `UiCommand` finished; the GTK side
//! resolves the fluent status key via `fl_key` instead of carrying
//! string keys across the channel.

/// A finished action's status kind - `fl_key` resolves the toast
/// text so no fluent key strings travel on the wire.
#[derive(Debug, Clone, Copy)]
pub enum ActionDone {
    /// `startProcess` spawned the process.
    Started,
    /// `stopProcess` stopped the process.
    Stopped,
    /// `restartProcess` respawned the process.
    Restarted,
    /// `sendSignal` delivered the signal.
    SignalSent,
    /// A `Set*`/`Report*` contract call landed.
    Updated,
    /// `saveContractProfile` stored the profile.
    ProfileSaved,
    /// `applyContractProfile` dispatched the profile.
    ProfileApplied,
    /// `deleteContractProfile` removed the profile.
    ProfileDeleted,
}

impl ActionDone {
    /// The fluent key of the status text shown in the toast.
    pub fn fl_key(self) -> &'static str {
        match self {
            Self::Started => "status-started",
            Self::Stopped => "status-stopped",
            Self::Restarted => "status-restarted",
            Self::SignalSent => "status-signal-sent",
            Self::Updated => "status-updated",
            Self::ProfileSaved => "status-profile-saved",
            Self::ProfileApplied => "status-profile-applied",
            Self::ProfileDeleted => "status-profile-deleted",
        }
    }
}
