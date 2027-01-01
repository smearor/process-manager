//! `apply_contract_profile()` method of [`ProcessManagerClient`].

use process_manager_model::Label;
use process_manager_model::ProcessId;
use process_manager_model::ProfileName;

use crate::ClientError;
use crate::ProcessManagerClient;
use crate::mutations::apply_contract_profile::query::ApplyContractProfileMutation;
use crate::mutations::apply_contract_profile::query::ApplyContractProfileVariables;

impl ProcessManagerClient {
    /// Applies the contract profile `<label>/<name>` to every process
    /// running under `label` - returns the ids of the processes the
    /// profile was dispatched to (`applyContractProfile` mutation).
    pub async fn apply_contract_profile(&self, label: &Label, name: &ProfileName) -> Result<Vec<ProcessId>, ClientError> {
        self.call_mutation::<ApplyContractProfileMutation, _, _>(
            "applyContractProfile",
            ApplyContractProfileVariables {
                label: label.clone(),
                name: name.clone(),
            },
        )
        .await
    }
}
