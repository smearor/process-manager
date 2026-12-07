//! `UiMsg` - updates pushed from the client runtime thread into the
//! GTK main context.

use process_manager_model::ProcessInfo;

/// A runtime update for the UI; status kinds carry fluent keys so
/// the GTK side renders them translated.
#[derive(Debug)]
pub enum UiMsg {
    /// A fresh process snapshot replaces the list.
    Snapshot(Vec<ProcessInfo>),
    /// The event subscription is established.
    Connected,
    /// The daemon's `security.allowed_commands` list, fetched on
    /// connect - the start dialog offers these as daemon-known
    /// commands.
    AllowedCommands(Vec<String>),
    /// The connection dropped; the runtime retries with backoff.
    Disconnected,
    /// An action finished - carries the fluent key for the status
    /// text (`status-stopped`, `status-restarted`, `status-signal-sent`).
    ActionDone(&'static str),
    /// A call failed; the error text is shown verbatim.
    Error(String),
}
