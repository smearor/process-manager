//! `applications()` method of [`ProcessManagerClient`].

use process_manager_model::DesktopApplication;

use crate::ClientError;
use crate::ProcessManagerClient;
use crate::queries::applications::query::ApplicationsQuery;

impl ProcessManagerClient {
    /// Desktop applications installed on the daemon's host
    /// (`applications` query) - XDG `Type=Application` `.desktop`
    /// entries as spawnable records, sorted by name. Remote clients
    /// use this to offer real programs for `startProcess`; a local
    /// `.desktop` scan would list the wrong machine's applications.
    pub async fn applications(&self) -> Result<Vec<DesktopApplication>, ClientError> {
        self.call_query::<ApplicationsQuery, _, _>("applications", ()).await
    }
}
