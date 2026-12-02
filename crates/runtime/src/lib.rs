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

mod command;
mod engine_handle;
mod engine_runtime;
mod snapshot;
mod snapshot_revision;

pub use command::ControlCommand;
pub use engine_handle::EngineHandle;
pub use engine_runtime::COMMAND_CHANNEL_CAPACITY;
pub use engine_runtime::EVENT_CHANNEL_CAPACITY;
pub use engine_runtime::EngineRuntime;
pub use snapshot::EngineSnapshot;
pub use snapshot_revision::SnapshotRevision;
