//! `McpTransport` - which transport an [`McpInterface`] binds.

use std::net::SocketAddr;

/// The transport [`crate::McpInterface::serve`] runs: plain
/// stdin/stdout for a host-spawned MCP session, or the
/// streamable-HTTP endpoint behind the bearer-token check.
pub enum McpTransport {
    /// stdin/stdout - the `--mcp-stdio` mode where the MCP host
    /// spawns the daemon and owns the streams.
    Stdio,
    /// The streamable-HTTP endpoint on `/mcp`.
    Http {
        /// TCP bind address.
        addr: SocketAddr,
        /// Host-header allowlist extension beyond loopback and the
        /// bound address (remote clients dialing a LAN IP get `403`
        /// otherwise - the rmcp DNS-rebinding guard).
        allowed_hosts: Vec<String>,
    },
}
