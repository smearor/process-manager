//! `processes()` method of [`ProcessManagerClient`].

use process_manager_model::ProcessInfo;

use crate::ClientError;
use crate::ProcessManagerClient;
use crate::queries::processes::query::ProcessesQuery;

impl ProcessManagerClient {
    /// All managed processes with their current state (`processes`
    /// query).
    pub async fn processes(&self) -> Result<Vec<ProcessInfo>, ClientError> {
        self.call_query::<ProcessesQuery, _, _>("processes", ()).await
    }
}
