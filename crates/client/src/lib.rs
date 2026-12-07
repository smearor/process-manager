//! Typed GraphQL client for the process-manager daemon.
//!
//! [`ProcessManagerClient`] covers the full schema surface: the two
//! queries, all five mutations and the `processEvents` subscription,
//! typed end to end - model types in, model types out. Documents are
//! built by `cynic` fragments checked against
//! `crates/graphql/schema.graphql` at compile time (no hand-written
//! query strings); subscriptions run over the `graphql-transport-ws`
//! protocol on a raw `tokio-tungstenite` socket.
//!
//! Authentication mirrors the daemon: a Bearer token resolved from the
//! `--token` flag / `client.toml` /
//! `$XDG_RUNTIME_DIR/process-manager/auth.token` (in that order) rides
//! on the HTTP header and the WS `connection_init` payload.
//!
//! # Quickstart
//!
//! ```no_run
//! use process_manager_client::ProcessManagerClient;
//! use process_manager_client::ClientError;
//!
//! # async fn example() -> Result<(), ClientError> {
//! let client = ProcessManagerClient::new_default()?;
//! for process in client.processes().await? {
//!     println!("{} [{}] - {:?}", process.label.as_str(), process.pid, process.state);
//! }
//! # Ok(())
//! # }
//! ```

mod client;
mod config;
mod endpoint;
mod error;
mod event;
mod mutations;
mod queries;
mod selector;
mod subscriptions;
mod token;
mod wire;
mod ws;

pub use client::ProcessManagerClient;
pub use config::ClientConfig;
pub use endpoint::Endpoint;
pub use error::ClientError;
pub use event::ProcessEvent;
/// Model types consumed and returned by the client - re-exported so
/// callers don't need a second `process-manager-model` dependency for
/// the common cases (`ProcessInfo`, `StartProcessArgs`, `Signal`, ...).
pub use process_manager_model as model;
pub use selector::ProcessSelector;
pub use subscriptions::process_events::ProcessEventsFilter;
pub use token::ClientToken;
