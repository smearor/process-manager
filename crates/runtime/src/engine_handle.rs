use crate::ControlCommand;
use crate::EngineSnapshot;
use process_manager_model::DomainEvent;
use smearor_commons_daemon::RuntimeHandle;

/// Cloneable consumer-side handle for interface crates - the
/// [`RuntimeHandle`] pattern instantiated for the process manager.
///
/// Provides event subscription, snapshot access and the control channel -
/// everything an interface needs without engine access, plus
/// `send_confirmed` confirmation semantics for mutations.
pub type EngineHandle = RuntimeHandle<DomainEvent, EngineSnapshot, ControlCommand>;
