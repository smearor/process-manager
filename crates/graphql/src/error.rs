use async_graphql::Error;
use async_graphql::ErrorExtensions;
use process_manager_runtime::PolicyError;

/// Failure modes of the GraphQL interface.
///
/// Every variant carries a machine-readable `extensions.code` into the
/// GraphQL response (Apollo convention) so clients switch on the kind
/// instead of parsing message text - the messages stay human-readable
/// for GraphiQL and logs.
#[derive(Debug, thiserror::Error)]
pub enum GraphqlError {
    /// The `id`/`label` selector received both or neither.
    #[error("exactly one of 'id' or 'label' is required")]
    SelectorRequired,

    /// The `kinds` subscription filter was an explicitly empty list -
    /// omitting it means "all kinds".
    #[error("kinds must not be empty - omit it for all kinds")]
    EmptyKindsFilter,

    /// `security.remote_mutation = "off"` rejects every mutation; queries
    /// and subscriptions still pass.
    #[error("mutations are disabled (security.remote_mutation = \"off\")")]
    MutationsDisabled,

    /// `allowlist` policy: the spawn command is not declared in
    /// `security.allowed_commands`.
    #[error("command '{0}' is not in security.allowed_commands")]
    CommandNotAllowed(String),

    /// `startApplication` could not resolve the desktop file - unknown
    /// path/id/name or a non-launchable entry.
    #[error("unknown or unlaunchable desktop application: {0}")]
    ApplicationNotFound(String),

    /// The `connection_init` payload missed or carried a wrong
    /// `authToken`.
    #[error("unauthorized: missing or invalid authToken in connection_init payload")]
    Unauthorized,

    /// The control channel to the engine runtime is closed.
    #[error("control channel closed - engine runtime is not running")]
    ChannelClosed,

    /// The engine runtime dropped the command's reply oneshot.
    #[error("engine runtime dropped the command reply")]
    ReplyDropped,

    /// The engine applied a command and returned a domain error
    /// (`ProcessManagerError`, `StopManyError`).
    #[error("engine rejected the command: {0}")]
    EngineRejected(String),
}

impl From<PolicyError> for GraphqlError {
    fn from(error: PolicyError) -> Self {
        match error {
            PolicyError::MutationsDisabled => Self::MutationsDisabled,
            PolicyError::CommandNotAllowed(command) => Self::CommandNotAllowed(command),
        }
    }
}

impl GraphqlError {
    /// The `extensions.code` clients see in the GraphQL response.
    pub fn code(&self) -> &'static str {
        match self {
            Self::SelectorRequired | Self::EmptyKindsFilter | Self::ApplicationNotFound(_) => "BAD_USER_INPUT",
            Self::MutationsDisabled | Self::CommandNotAllowed(_) => "FORBIDDEN",
            Self::Unauthorized => "UNAUTHENTICATED",
            Self::ChannelClosed | Self::ReplyDropped => "UNAVAILABLE",
            Self::EngineRejected(_) => "PROCESS_MANAGER_ERROR",
        }
    }
}

impl GraphqlError {
    /// Lifts the typed failure into a GraphQL error carrying `code` in
    /// `extensions`.
    ///
    /// Deliberately a method rather than `From`: `async_graphql::Error`
    /// has a blanket `From<T: Display>` impl that would conflict - and
    /// silently drop the `code` extension for anything converting
    /// through it.
    pub fn into_error(self) -> Error {
        let code = self.code();
        Error::new(self.to_string()).extend_with(move |_, extensions| extensions.set("code", code))
    }
}
