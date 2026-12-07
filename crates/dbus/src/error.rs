use thiserror::Error;
use zbus::fdo;

/// Errors the D-Bus service maps onto `org.freedesktop.DBus.Error.*`
/// replies.
///
/// The wire mapping happens in [`From<DbusError> for fdo::Error`]:
/// policy violations and malformed arguments become `AccessDenied`/
/// `InvalidArgs`, runtime failures become `Failed`.
#[derive(Debug, Error)]
pub enum DbusError {
    /// `config_json` of a `StartProcess` call did not deserialize into
    /// [`process_manager_model::StartProcessArgs`].
    #[error("invalid process config: {0}")]
    InvalidConfig(String),

    /// The engine's control channel closed - the runtime is gone.
    #[error("control channel closed - the engine runtime is gone")]
    ChannelClosed,

    /// The engine dropped the reply channel without answering.
    #[error("the engine dropped the command reply")]
    ReplyDropped,

    /// The engine executed the command but rejected the operation
    /// (unknown process, invalid transition, ...).
    #[error("{0}")]
    EngineRejected(String),
}

impl From<DbusError> for fdo::Error {
    fn from(error: DbusError) -> Self {
        match error {
            DbusError::InvalidConfig(message) => fdo::Error::InvalidArgs(message),
            error => fdo::Error::Failed(error.to_string()),
        }
    }
}
