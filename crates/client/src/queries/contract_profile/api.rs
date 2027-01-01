//! `contract_profile()` method of [`ProcessManagerClient`].

use process_manager_model::ApplicationKey;
use process_manager_model::ContractProfile;
use process_manager_model::ProfileName;

use crate::ClientError;
use crate::ProcessManagerClient;
use crate::queries::contract_profile::query::ContractProfileQuery;
use crate::queries::contract_profile::query::ContractProfileVariables;

impl ProcessManagerClient {
    /// The contract profile `<application>/<name>` (`contractProfile`
    /// query) - `None` when it does not exist.
    pub async fn contract_profile(&self, application: &ApplicationKey, name: &ProfileName) -> Result<Option<ContractProfile>, ClientError> {
        self.call_query::<ContractProfileQuery, _, _>(
            "contractProfile",
            ContractProfileVariables {
                application: application.clone(),
                name: name.clone(),
            },
        )
        .await
    }
}
