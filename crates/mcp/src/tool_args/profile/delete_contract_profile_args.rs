//! `DeleteContractProfileArgs` - arguments for the
//! `delete_contract_profile` tool.

use process_manager_model::ApplicationKey;
use process_manager_model::ProfileName;
use schemars::JsonSchema;
use serde::Deserialize;

/// Arguments for `delete_contract_profile`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct DeleteContractProfileArgs {
    /// The application directory the profile lives under (the managed
    /// app's label).
    pub application: ApplicationKey,
    /// The profile's name.
    pub name: ProfileName,
}
