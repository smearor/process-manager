//! `UiMsg` - updates pushed from the client runtime thread into the
//! GTK main context.

use process_manager_model::ProcessId;
use process_manager_model::ProcessInfo;

use crate::action_done::ActionDone;

/// A runtime update for the UI; `ActionDone` resolves its status
/// text's fluent key so the GTK side renders it translated.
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
    /// An action finished - the variant resolves the status text's
    /// fluent key.
    ActionDone(ActionDone),
    /// The selected process's full record for the contract sidebar.
    /// `id` echoes the request so a stale reply can't overwrite a
    /// newer selection; `info` is `None` when the process vanished
    /// between selection and fetch.
    ContractState {
        /// The process the record was fetched for.
        id: ProcessId,
        /// The fetched record (`config` carries the contract state).
        info: Option<Box<ProcessInfo>>,
    },
    /// A call failed; the error text is shown verbatim.
    Error(String),
}
