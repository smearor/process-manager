//! `GraphqlInterface` - the GraphQL [`DaemonInterface`]: carries
//! the runtime handle plus the endpoint configuration (bind
//! address, bearer auth, remote-shutdown notification,
//! contract-state slot) [`crate::serve`] wires into the router.

use process_manager_runtime::EngineHandle;
use process_manager_runtime::InterfaceAuth;
use smearor_commons_daemon::DaemonInterface;
use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::OnceLock;
use tokio::sync::Notify;

/// The GraphQL daemon interface - the adapter presenting
/// [`crate::serve`]'s signature through the shared
/// [`DaemonInterface`] contract the daemon's `spawn_interface`
/// consumes.
pub struct GraphqlInterface {
    /// The shared runtime handle the resolvers dispatch on.
    handle: EngineHandle,
    /// TCP bind address of the axum endpoint.
    addr: SocketAddr,
    /// Bearer-token gate plus the remote-mutation command allowlist.
    auth: InterfaceAuth,
    /// Wakes the daemon's shutdown when a remote `Shutdown` mutation
    /// is served.
    remote_shutdown: Arc<Notify>,
    /// Filled by the D-Bus service once its session connection
    /// exists - resolvers merge live `GetAll` results through it.
    contract_state: Arc<OnceLock<process_manager_dbus::ContractStateSource>>,
}

impl GraphqlInterface {
    /// The interface over `handle`, bound to `addr`.
    pub fn new(
        handle: EngineHandle,
        addr: SocketAddr,
        auth: InterfaceAuth,
        remote_shutdown: Arc<Notify>,
        contract_state: Arc<OnceLock<process_manager_dbus::ContractStateSource>>,
    ) -> Self {
        Self {
            handle,
            addr,
            auth,
            remote_shutdown,
            contract_state,
        }
    }
}

impl DaemonInterface for GraphqlInterface {
    fn name(&self) -> &'static str {
        "GraphQL"
    }

    type Error = io::Error;

    async fn serve(self) -> Result<(), Self::Error> {
        crate::serve::serve(self.handle, self.addr, self.auth, self.remote_shutdown, self.contract_state).await
    }
}
