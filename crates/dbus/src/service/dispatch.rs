//! `dispatch` - sends a [`ControlCommand`] through the [`EngineHandle`]
//! and resolves its reply oneshot; shared by all `#[interface]` impls.

use crate::DbusError;
use process_manager_runtime::ControlCommand;
use process_manager_runtime::EngineHandle;
use process_manager_runtime::ReplyReceiver;
use std::fmt::Display;
use zbus::fdo;

/// Sends `command` to the engine runtime and resolves its reply -
/// the D-Bus counterpart of the GraphQL `dispatch` helper.
pub(crate) async fn dispatch<T, E: Display>(handle: &EngineHandle, command: ControlCommand, reply: ReplyReceiver<T, E>) -> fdo::Result<T> {
    handle.send_command(command).await.map_err(|_| DbusError::ChannelClosed)?;
    reply
        .await
        .map_err(|_| DbusError::ReplyDropped)?
        .map_err(|error| DbusError::EngineRejected(error.to_string()).into())
}
