//! D-Bus interface for the process manager.
//!
//! Serves `io.smearor.ProcessManager1` at `/io/smearor/ProcessManager` on the
//! session bus under a configurable well-known name ([`BUS_NAME`] by
//! session bus: methods mirror the GraphQL mutations (`StartProcess`,
//! `StopProcess`, `RestartProcess`, `SendSignal`, `StopLabel`,
//! `RestartLabel`, `ListProcesses`, `Shutdown`) and one `#[zbus(signal)]`
//! per [`EventKind`](process_manager_model::EventKind) carries the typed
//! [`ProcessEventData`] payload.
//!
//! No token authentication - the session bus is already scoped to the
//! owning user, so `security.remote_mutation` (HTTP-only by design) does
//! not apply. [`serve`] runs the service; the daemon spawns it on the
//! shared tokio runtime next to the GraphQL interface.

mod contract_state;
mod dbus_interface;
pub mod discovery;
mod error;
mod forward;
mod listen;
mod properties;
mod serve;
mod service;

pub use contract_state::ContractStateSource;
pub use dbus_interface::DbusInterface;
pub use discovery::ChildServices;
pub use discovery::Discovery;
pub use discovery::ServiceMap;
pub use error::DbusError;
pub use serve::BUS_NAME;
pub use serve::OBJECT_PATH;
pub use serve::serve;
pub use service::ProcessManagerService;
