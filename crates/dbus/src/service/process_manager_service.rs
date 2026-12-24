//! The object served at [`crate::OBJECT_PATH`] - a thin holder for the
//! [`EngineHandle`]; the `#[interface]` impl lives in `interface.rs`.

use crate::DbusError;
use crate::discovery::ServiceMap;
use process_manager_runtime::ControlCommand;
use process_manager_runtime::EngineHandle;
use process_manager_runtime::ReplyReceiver;
use std::fmt::Display;
use std::sync::Arc;
use tokio::sync::Notify;
use zbus::fdo;

/// D-Bus object exposing process control on
/// `io.smearor.ProcessManager1`.
///
/// Stateless beyond the handle - every method dispatches a
/// [`ControlCommand`] and awaits its reply oneshot.
pub struct ProcessManagerService {
    /// Cloneable runtime handle used to read the snapshot and dispatch
    /// control commands.
    handle: EngineHandle,
    /// Wakes the daemon's main task after a successful remote `Shutdown`
    /// - the daemon then runs its normal stop-all path and exits.
    remote_shutdown: Arc<Notify>,
    /// Discovered `io.smearor.*` endpoints of managed children - read
    /// for the `capabilities` overlay and for property forwarding.
    services: ServiceMap,
}

impl ProcessManagerService {
    /// Creates the service object bound to the engine runtime;
    /// `remote_shutdown` is notified when `Shutdown` succeeds so the
    /// daemon exits instead of outliving its engine.
    pub fn new(handle: EngineHandle, remote_shutdown: Arc<Notify>, services: ServiceMap) -> Self {
        Self {
            handle,
            remote_shutdown,
            services,
        }
    }

    /// Cloneable runtime handle used to read the snapshot and dispatch
    /// control commands.
    pub fn handle(&self) -> &EngineHandle {
        &self.handle
    }

    /// The notify the daemon's main task observes for remote shutdown.
    pub fn remote_shutdown(&self) -> &Arc<Notify> {
        &self.remote_shutdown
    }

    /// The discovered smearor endpoints of managed children.
    pub fn services(&self) -> &ServiceMap {
        &self.services
    }

    /// Sends `command` to the engine runtime and resolves its reply -
    /// the D-Bus counterpart of the GraphQL `dispatch` helper.
    pub async fn dispatch<T, E: Display>(&self, command: ControlCommand, reply: ReplyReceiver<T, E>) -> fdo::Result<T> {
        self.handle.send_command(command).await.map_err(|_| DbusError::ChannelClosed)?;
        reply
            .await
            .map_err(|_| DbusError::ReplyDropped)?
            .map_err(|error| DbusError::EngineRejected(error.to_string()).into())
    }
}
