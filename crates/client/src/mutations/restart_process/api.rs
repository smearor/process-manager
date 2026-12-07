//! `restart_process()` method of [`ProcessManagerClient`].

use process_manager_model::ProcessId;

use crate::ClientError;
use crate::ProcessManagerClient;
use crate::ProcessSelector;
use crate::mutations::restart_process::query::RestartProcessMutation;

impl ProcessManagerClient {
    /// Restarts the selected process(es), returning the new
    /// [`ProcessId`]s (`restartProcess` mutation).
    pub async fn restart_process(&self, selector: &ProcessSelector) -> Result<Vec<ProcessId>, ClientError> {
        self.call_mutation::<RestartProcessMutation, _, _>("restartProcess", selector.clone()).await
    }
}
