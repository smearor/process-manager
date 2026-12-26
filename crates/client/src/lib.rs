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
/// Newtype bindings for contract argument types (`Rotation`,
/// `FillStrategy`, `NamedColors`, ...) that cannot carry `cynic`
/// impls in this crate - the orphan rule forbids them on the sibling
/// model types. Functionally part of the public API, hidden from the
/// docs because callers should use the sibling model types directly.
#[doc(hidden)]
pub mod contract_args;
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
pub use mutations::presentation::PresentationReportInput;
pub use mutations::rotation::RotationReportInput;
pub use mutations::style::StyleReportInput;
pub use mutations::surface::SurfaceReportInput;
/// Model types consumed and returned by the client - re-exported so
/// callers don't need a second `process-manager-model` dependency for
/// the common cases (`ProcessInfo`, `StartProcessArgs`, `Signal`, ...).
pub use process_manager_model as model;
pub use selector::ProcessSelector;
/// The `io.smearor.Rotation1` contract types (`RotationProperty`,
/// `FillStrategy`, `AnimationKind`, ...) consumed by the setters.
pub use smearor_presentation_model as presentation_model;
pub use smearor_rotation_model as rotation_model;
/// The `io.smearor.Style1` contract types (`StyleProperty`,
/// `ColorScheme`, `NamedColors`).
pub use smearor_theme_model as theme_model;
/// The `io.smearor.Surface1` contract types (`SurfaceProperty`,
/// `AnimationEasing`).
pub use smearor_translucency_model as translucency_model;
pub use subscriptions::process_events::ProcessEventsFilter;
pub use token::ClientToken;
