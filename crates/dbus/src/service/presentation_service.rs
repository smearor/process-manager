//! The object serving `io.smearor.ProcessManager1.Presentation` at
//! [`crate::OBJECT_PATH`] and - instance-scoped - under
//! `<OBJECT_PATH>/<segment>`; a thin holder for the [`EngineHandle`]
//! plus the instance selector. The `#[interface]` impl lives in
//! `interface/presentation.rs`.

use process_manager_model::InstanceId;
use process_manager_runtime::EngineHandle;

/// D-Bus object proxying `io.smearor.Presentation1` property writes to
/// managed children.
///
/// Stateless beyond the handle and the instance selector - every
/// method dispatches a
/// [`ControlCommand`](process_manager_runtime::ControlCommand) and
/// awaits its reply oneshot. `instance` is `None` for the canonical
/// object and `Some(segment)` on the per-instance objects
/// [`InstanceRegistry`](crate::service::InstanceRegistry) serves.
pub(crate) struct PresentationService {
    /// Cloneable runtime handle used to read the snapshot and dispatch
    /// control commands.
    handle: EngineHandle,

    /// The instance segment this object scopes its commands to -
    /// `None` on the canonical path.
    instance: Option<InstanceId>,
}

impl PresentationService {
    /// Creates the canonical interface object bound to the engine
    /// runtime.
    pub(crate) fn new(handle: EngineHandle) -> Self {
        Self::new_at(handle, None)
    }

    /// Creates the interface object scoped to one instance segment.
    pub(crate) fn new_at(handle: EngineHandle, instance: Option<InstanceId>) -> Self {
        Self { handle, instance }
    }

    /// Cloneable runtime handle used to read the snapshot and dispatch
    /// control commands.
    pub(crate) fn handle(&self) -> &EngineHandle {
        &self.handle
    }

    /// The instance segment this object scopes its commands to -
    /// `None` addresses the canonical contract surface.
    pub(crate) fn instance(&self) -> Option<InstanceId> {
        self.instance.clone()
    }
}
