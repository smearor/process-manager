//! `McpInterface` - the MCP [`DaemonInterface`]: carries the
//! runtime handle, interface auth and the [`McpTransport`] choice
//! [`serve_stdio`](crate::serve_stdio)/[`serve_http`](crate::serve_http)
//! serve.

use crate::McpTransport;
use process_manager_runtime::EngineHandle;
use process_manager_runtime::InterfaceAuth;
use smearor_commons_daemon::DaemonInterface;
use std::io;
use std::net::SocketAddr;

/// The MCP daemon interface - the adapter presenting the two
/// `serve_*` transports through the shared [`DaemonInterface`]
/// contract the daemon's `spawn_interface` consumes.
pub struct McpInterface {
    /// The shared runtime handle the tools dispatch on.
    handle: EngineHandle,
    /// Bearer-token gate plus the remote-mutation command allowlist.
    auth: InterfaceAuth,
    /// Stdio or streamable-HTTP.
    transport: McpTransport,
}

impl McpInterface {
    /// The `--mcp-stdio` interface - the MCP host spawns the daemon
    /// and owns stdin/stdout.
    pub fn stdio(handle: EngineHandle, auth: InterfaceAuth) -> Self {
        Self {
            handle,
            auth,
            transport: McpTransport::Stdio,
        }
    }

    /// The streamable-HTTP interface on `/mcp`, bound to `addr`.
    pub fn http(handle: EngineHandle, auth: InterfaceAuth, addr: SocketAddr, allowed_hosts: Vec<String>) -> Self {
        Self {
            handle,
            auth,
            transport: McpTransport::Http { addr, allowed_hosts },
        }
    }
}

impl DaemonInterface for McpInterface {
    fn name(&self) -> &'static str {
        "MCP"
    }

    type Error = io::Error;

    async fn serve(self) -> Result<(), Self::Error> {
        match self.transport {
            McpTransport::Stdio => crate::serve::serve_stdio(self.handle, self.auth).await,
            McpTransport::Http { addr, allowed_hosts } => crate::serve::serve_http(self.handle, addr, self.auth, allowed_hosts).await,
        }
    }
}
