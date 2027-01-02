//! `DbusInterface` - the D-Bus [`DaemonInterface`]: carries the
//! runtime handle plus the session-bus configuration (name
//! override, remote-shutdown notification, contract-state slot)
//! [`crate::serve`] wires into the service.

use crate::contract_state::ContractStateSource;
use process_manager_runtime::EngineHandle;
use smearor_commons_daemon::BusName;
use smearor_commons_daemon::DaemonInterface;
use std::sync::Arc;
use std::sync::OnceLock;
use tokio::sync::Notify;

/// The D-Bus daemon interface - the adapter presenting
/// [`crate::serve`]'s signature through the shared
/// [`DaemonInterface`] contract the daemon's `spawn_interface`
/// consumes.
pub struct DbusInterface {
    /// The shared runtime handle the service methods dispatch on.
    handle: EngineHandle,
    /// Well-known-name override - `None` requests
    /// [`crate::BUS_NAME`].
    bus_name: Option<BusName>,
    /// Wakes the daemon's shutdown when a remote `Shutdown` method
    /// is served.
    remote_shutdown: Arc<Notify>,
    /// Published once the session connection exists - GraphQL
    /// resolvers merge live `GetAll` results through it.
    contract_state: Arc<OnceLock<ContractStateSource>>,
}

impl DbusInterface {
    /// The interface over `handle`, requesting `bus_name`
    /// ([`crate::BUS_NAME`] when `None`).
    pub fn new(handle: EngineHandle, bus_name: Option<BusName>, remote_shutdown: Arc<Notify>, contract_state: Arc<OnceLock<ContractStateSource>>) -> Self {
        Self {
            handle,
            bus_name,
            remote_shutdown,
            contract_state,
        }
    }
}

impl DaemonInterface for DbusInterface {
    fn name(&self) -> &'static str {
        "D-Bus"
    }

    type Error = zbus::Error;

    async fn serve(self) -> Result<(), Self::Error> {
        crate::serve::serve(self.handle, self.bus_name, self.remote_shutdown, self.contract_state).await
    }
}
