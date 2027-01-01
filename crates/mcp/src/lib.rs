//! MCP server exposing the process manager to AI clients.
//!
//! Wraps an [`EngineHandle`](process_manager_runtime::EngineHandle) as an
//! `rmcp` server: tools mirroring the control commands (`start_process`,
//! `stop_process`, `restart_process`, `send_signal`, `stop_label`,
//! `restart_label`, `list_processes`) plus read-only resources under
//! `processmanager://` (`processmanager://processes`,
//! `processmanager://process/{id}`).
//!
//! [`serve_stdio`] speaks MCP on stdin/stdout without authentication -
//! the MCP host spawns the server itself; [`serve_http`] serves a
//! streamable-HTTP endpoint on `/mcp` behind the shared
//! [`InterfaceAuth`](process_manager_runtime::InterfaceAuth) bearer
//! check. `security.remote_mutation` applies to both transports - the
//! tools are a remote-control channel like the HTTP interfaces.

mod mcp_interface;
mod mcp_transport;
mod serve;
mod server;
mod tool_args;

pub use mcp_interface::McpInterface;
pub use mcp_transport::McpTransport;
pub use serve::serve_http;
pub use serve::serve_stdio;
pub use server::ProcessManagerMcp;
