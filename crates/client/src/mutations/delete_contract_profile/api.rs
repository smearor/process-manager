//! `delete_contract_profile()` method of [`ProcessManagerClient`].

use process_manager_model::ApplicationKey;
use process_manager_model::ProfileName;

use crate::ClientError;
use crate::ProcessManagerClient;
use crate::mutations::delete_contract_profile::query::DeleteContractProfileMutation;
use crate::mutations::delete_contract_profile::query::DeleteContractProfileVariables;

impl ProcessManagerClient {
    /// Deletes the contract profile `<application>/<name>` -
    /// `false` when it did not exist (`deleteContractProfile`
    /// mutation).
    pub async fn delete_contract_profile(&self, application: &ApplicationKey, name: &ProfileName) -> Result<bool, ClientError> {
        self.call_mutation::<DeleteContractProfileMutation, _, _>(
            "deleteContractProfile",
            DeleteContractProfileVariables {
                application: application.clone(),
                name: name.clone(),
            },
        )
        .await
    }
}
