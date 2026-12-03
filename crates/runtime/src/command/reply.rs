use process_manager_engine::ProcessManagerError;

/// Reply channel of a [`crate::ControlCommand`] variant - the sending
/// half the runtime resolves with the engine operation's result.
///
/// `E` defaults to [`ProcessManagerError`]; group operations reporting
/// per-member failures use `Reply<T, StopManyError>`.
pub type Reply<T, E = ProcessManagerError> = smearor_commons_daemon::Reply<T, E>;

/// The receiving half of a command's [`Reply`] channel - what the
/// `ControlCommand::*` constructors hand back to the caller.
pub type ReplyReceiver<T, E = ProcessManagerError> = smearor_commons_daemon::ReplyReceiver<T, E>;
