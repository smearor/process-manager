//! `ProcessManagerMcp` - the MCP server type bridging the
//! [`EngineHandle`] and the interface auth policy to tools and
//! resources.

use process_manager_runtime::EngineHandle;
use process_manager_runtime::InterfaceAuth;

/// MCP server bridging the [`EngineHandle`] to tools and resources.
#[derive(Clone)]
pub struct ProcessManagerMcp {
    /// Runtime handle shared by all tool impls.
    pub(crate) handle: EngineHandle,
    /// Bearer-token check (HTTP) and mutation policy (all transports).
    pub(crate) auth: InterfaceAuth,
}

impl ProcessManagerMcp {
    /// Creates the MCP server for the given runtime handle.
    pub fn new(handle: EngineHandle, auth: InterfaceAuth) -> Self {
        Self { handle, auth }
    }
}
