//! Runtime hub between the process-manager engine and the daemon interfaces.
//!
//! [`EngineRuntime`] owns the [`ProcessManager`], drains the control channel,
//! translates reaper [`ProcessExitEvent`]s into broadcast [`DomainEvent`]s and
//! publishes [`EngineSnapshot`]s on a `watch` channel. [`EngineHandle`] is the
//! cloneable consumer side handed to interface crates - it provides event
//! subscription, snapshot access and command sending without engine access.
//!
//! The daemon runs [`EngineRuntime::run`] on a dedicated thread and hands the
//! handle to the GraphQL, D-Bus and MCP interfaces; embedded consumers drive
//! [`EngineRuntime::pump`] from their own event loop.
//!
//! The channel plumbing is the generic [`smearor_commons_daemon::RuntimeHub`]/
//! [`RuntimeHandle`](smearor_commons_daemon::RuntimeHandle) pattern -
//! `EngineHandle` is a type alias over the domain types.

mod command;
mod engine_handle;
mod engine_runtime;
mod interface_auth;
mod policy_error;
mod remote_mutation_policy;
mod snapshot;
mod snapshot_fingerprint;

pub use command::ControlCommand;
pub use command::Reply;
pub use command::ReplyReceiver;
pub use engine_handle::EngineHandle;
pub use engine_runtime::COMMAND_CHANNEL_CAPACITY;
pub use engine_runtime::EVENT_CHANNEL_CAPACITY;
pub use engine_runtime::EngineRuntime;
pub use interface_auth::InterfaceAuth;
pub use policy_error::PolicyError;
pub use remote_mutation_policy::RemoteMutationPolicy;
pub use smearor_commons_daemon::Confirmed;
pub use smearor_commons_daemon::DispatchError;
pub use smearor_commons_daemon::RuntimeLoop;
pub use snapshot::EngineSnapshot;
