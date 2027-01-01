//! `UiMsg` - updates pushed from the client runtime thread into the
//! GTK main context.

use process_manager_model::ContractProfile;
use process_manager_model::ProcessId;
use process_manager_model::ProcessInfo;
use process_manager_model::ProcessMetrics;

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
    /// The contract profiles stored under `application` (a managed
    /// app's label) - `application` echoes the request so a stale
    /// reply can't overwrite a newer selection's list.
    Profiles {
        /// The application directory the profiles were listed under.
        application: String,
        /// The stored profiles.
        profiles: Vec<ContractProfile>,
    },
    /// A `/proc` utilization sample for one process - arrives on the
    /// daemon's metrics interval and updates the row in place.
    Metrics {
        /// The process the sample belongs to.
        id: ProcessId,
        /// The latest sample.
        metrics: ProcessMetrics,
    },
    /// A call failed; the error text is shown verbatim.
    Error(String),
}
