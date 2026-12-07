//! `start_process()` method of [`ProcessManagerClient`].

use process_manager_model::Label;
use process_manager_model::ProcessId;
use process_manager_model::StartProcessArgs;

use crate::ClientError;
use crate::ProcessManagerClient;
use crate::mutations::start_process::query::StartProcessMutation;
use crate::mutations::start_process::variables::StartProcessVariables;

impl ProcessManagerClient {
    /// Spawns a process under `label` (`startProcess` mutation) -
    /// returns the new [`ProcessId`].
    pub async fn start_process(&self, label: &Label, input: &StartProcessArgs) -> Result<ProcessId, ClientError> {
        self.call_mutation::<StartProcessMutation, _, _>(
            "startProcess",
            StartProcessVariables {
                label: label.clone(),
                input: input.clone(),
            },
        )
        .await
    }
}
