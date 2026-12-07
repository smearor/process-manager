//! `allowed_commands()` method of [`ProcessManagerClient`].

use crate::ClientError;
use crate::ProcessManagerClient;
use crate::queries::allowed_commands::query::AllowedCommandsQuery;

impl ProcessManagerClient {
    /// The daemon's remote-start allowlist (`allowedCommands` query) -
    /// `security.allowed_commands`, sorted. Meaningful only under
    /// `remote_mutation = "allowlist"`; empty otherwise.
    pub async fn allowed_commands(&self) -> Result<Vec<String>, ClientError> {
        self.call_query::<AllowedCommandsQuery, _, _>("allowedCommands", ()).await
    }
}
