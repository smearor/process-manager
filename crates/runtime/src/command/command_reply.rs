//! `CommandReply` - the pair every [`ControlCommand`] constructor
//! hands back: the command to dispatch into the runtime and the
//! receiving half resolving with the engine operation's result.

use super::ControlCommand;
use super::ReplyReceiver;
use process_manager_engine::ProcessManagerError;

/// The `(command, reply)` pair a `ControlCommand::*` constructor
/// returns - destructured by the interface layer into
/// `dispatch(handle, command, reply)`.
///
/// `T` is the reply payload type (`()` for one-shot operations,
/// `Vec<ProcessId>` for label-wide ones); `E` is the error type and
/// defaults to [`ProcessManagerError`].
pub struct CommandReply<T, E = ProcessManagerError> {
    /// The command to send into the engine runtime.
    pub command: ControlCommand,

    /// The receiving half of the command's reply channel - resolves
    /// with the engine operation's result once the runtime applies it.
    pub reply: ReplyReceiver<T, E>,
}

impl<T, E> CommandReply<T, E> {
    /// Pairs `command` with the receiving half of its reply channel.
    pub fn new(command: ControlCommand, reply: ReplyReceiver<T, E>) -> Self {
        Self { command, reply }
    }
}

impl<T, E> From<(ControlCommand, ReplyReceiver<T, E>)> for CommandReply<T, E> {
    /// Lifts the historical `(command, reply)` tuple form.
    fn from((command, reply): (ControlCommand, ReplyReceiver<T, E>)) -> Self {
        Self::new(command, reply)
    }
}
