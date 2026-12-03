use serde::Deserialize;
use serde::Serialize;

/// Default GraphQL HTTP port.
pub const DEFAULT_GRAPHQL_PORT: u16 = 7080;

/// Default MCP streamable-HTTP port.
pub const DEFAULT_MCP_PORT: u16 = 7090;

/// Interface bind ports - the servers are wired in later phases.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct InterfacesConfig {
    /// GraphQL HTTP/WS port (`127.0.0.1` bind).
    pub graphql_port: u16,

    /// MCP streamable-HTTP port (`127.0.0.1` bind).
    pub mcp_port: u16,
}

impl Default for InterfacesConfig {
    fn default() -> Self {
        Self {
            graphql_port: DEFAULT_GRAPHQL_PORT,
            mcp_port: DEFAULT_MCP_PORT,
        }
    }
}
