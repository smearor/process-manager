//! The object serving `io.smearor.ProcessManager1.Style` at
//! [`crate::OBJECT_PATH`] - a thin holder for the [`EngineHandle`];
//! the `#[interface]` impl lives in `interface/style.rs`.

use process_manager_runtime::EngineHandle;

/// D-Bus object proxying `io.smearor.Style1` property writes to
/// managed children.
///
/// Stateless beyond the handle - every method dispatches a
/// [`ControlCommand`](process_manager_runtime::ControlCommand) and
/// awaits its reply oneshot.
pub(crate) struct StyleService {
    /// Cloneable runtime handle used to read the snapshot and dispatch
    /// control commands.
    handle: EngineHandle,
}

impl StyleService {
    /// Creates the interface object bound to the engine runtime.
    pub(crate) fn new(handle: EngineHandle) -> Self {
        Self { handle }
    }

    /// Cloneable runtime handle used to read the snapshot and dispatch
    /// control commands.
    pub(crate) fn handle(&self) -> &EngineHandle {
        &self.handle
    }
}
