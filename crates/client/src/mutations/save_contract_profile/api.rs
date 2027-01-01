//! `save_contract_profile()` method of [`ProcessManagerClient`].

use process_manager_model::ProcessId;
use process_manager_model::ProfileName;

use crate::ClientError;
use crate::ProcessManagerClient;
use crate::mutations::save_contract_profile::query::SaveContractProfileMutation;
use crate::mutations::save_contract_profile::query::SaveContractProfileVariables;

impl ProcessManagerClient {
    /// Captures the four desired `io.smearor.*` config sections of
    /// process `id` as the contract profile `<id's label>/<name>`
    /// (`saveContractProfile` mutation).
    pub async fn save_contract_profile(&self, id: ProcessId, name: &ProfileName) -> Result<bool, ClientError> {
        self.call_mutation::<SaveContractProfileMutation, _, _>("saveContractProfile", SaveContractProfileVariables { id, name: name.clone() })
            .await
    }
}
