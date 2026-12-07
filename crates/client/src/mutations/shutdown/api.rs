//! `shutdown()` method of [`ProcessManagerClient`].

use crate::ClientError;
use crate::ProcessManagerClient;
use crate::mutations::shutdown::query::ShutdownMutation;

impl ProcessManagerClient {
    /// Shuts the engine runtime down - the daemon stops all managed
    /// processes and exits (`shutdown` mutation).
    pub async fn shutdown(&self) -> Result<bool, ClientError> {
        self.call_mutation::<ShutdownMutation, _, _>("shutdown", ()).await
    }
}
