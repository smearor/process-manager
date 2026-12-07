//! `stop_process()` method of [`ProcessManagerClient`].

use crate::ClientError;
use crate::ProcessManagerClient;
use crate::ProcessSelector;
use crate::mutations::stop_process::query::StopProcessMutation;

impl ProcessManagerClient {
    /// Stops the selected process(es) - signals, waits, escalates
    /// (`stopProcess` mutation).
    pub async fn stop_process(&self, selector: &ProcessSelector) -> Result<bool, ClientError> {
        self.call_mutation::<StopProcessMutation, _, _>("stopProcess", selector.clone()).await
    }
}
