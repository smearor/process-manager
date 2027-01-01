//! `contract_profiles()` method of [`ProcessManagerClient`].

use process_manager_model::ApplicationKey;
use process_manager_model::ContractProfile;

use crate::ClientError;
use crate::ProcessManagerClient;
use crate::queries::contract_profiles::query::ContractProfilesQuery;
use crate::queries::contract_profiles::query::ContractProfilesVariables;

impl ProcessManagerClient {
    /// Contract profiles stored for `application` - the managed app's
    /// label doubles as its profile directory (`contractProfiles`
    /// query).
    pub async fn contract_profiles(&self, application: &ApplicationKey) -> Result<Vec<ContractProfile>, ClientError> {
        self.call_query::<ContractProfilesQuery, _, _>(
            "contractProfiles",
            ContractProfilesVariables {
                application: application.clone(),
            },
        )
        .await
    }
}
