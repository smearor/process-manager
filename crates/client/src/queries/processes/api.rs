//! `processes()` method of [`ProcessManagerClient`].

use process_manager_model::ProcessInfo;

use crate::ClientError;
use crate::ProcessManagerClient;
use crate::queries::processes::query::ProcessesQuery;
use crate::wire::ProcessWire;

impl ProcessManagerClient {
    /// All managed processes with their current state (`processes`
    /// query).
    pub async fn processes(&self) -> Result<Vec<ProcessInfo>, ClientError> {
        let wires: Vec<ProcessWire> = self.call_query::<ProcessesQuery, _, _>("processes", ()).await?;
        Ok(wires.into_iter().map(ProcessInfo::from).collect())
    }
}
