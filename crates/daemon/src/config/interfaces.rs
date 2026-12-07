use serde::Deserialize;
use serde::Serialize;
use std::net::SocketAddr;

/// Default GraphQL port (bound to `127.0.0.1` unless overridden).
pub const DEFAULT_GRAPHQL_PORT: u16 = 7080;

/// Default MCP streamable-HTTP port (bound to `127.0.0.1` unless
/// overridden).
pub const DEFAULT_MCP_PORT: u16 = 7090;

/// Interface listen addresses.
///
/// The `--graphql-listen`/`--mcp-listen` CLI flags override these after
/// config loading (see the daemon's clap args). The defaults bind
/// loopback only; a `0.0.0.0` address exposes the interface to the
/// network - it stays protected by the bearer token / remote-mutation
/// policy in `security`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct InterfacesConfig {
    /// GraphQL HTTP/WS listen address (`http://ADDR/graphql`,
    /// subscriptions over `ws://ADDR/graphql`).
    pub graphql_listen: SocketAddr,

    /// MCP streamable-HTTP listen address.
    pub mcp_listen: SocketAddr,

    /// Extra `Host` header values the MCP endpoint accepts - the rmcp
    /// transport rejects non-loopback hosts as a DNS-rebinding guard.
    ///
    /// When `mcp_listen` is network-reachable, remote clients send the
    /// address they dialed (e.g. `Host: 192.168.178.81:7090`) which would
    /// otherwise be refused. Entries accept `host` (matches any port) or
    /// `host:port`; loopback and the bound address are always allowed.
    pub mcp_allowed_hosts: Vec<String>,
}

impl Default for InterfacesConfig {
    fn default() -> Self {
        Self {
            graphql_listen: SocketAddr::from(([127, 0, 0, 1], DEFAULT_GRAPHQL_PORT)),
            mcp_listen: SocketAddr::from(([127, 0, 0, 1], DEFAULT_MCP_PORT)),
            mcp_allowed_hosts: Vec::new(),
        }
    }
}
