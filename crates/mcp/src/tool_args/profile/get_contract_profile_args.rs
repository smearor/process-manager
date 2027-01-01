//! `GetContractProfileArgs` - arguments for the
//! `get_contract_profile` tool.

use process_manager_model::ApplicationKey;
use process_manager_model::ProfileName;
use schemars::JsonSchema;
use serde::Deserialize;

/// Arguments for `get_contract_profile`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct GetContractProfileArgs {
    /// The application directory the profile lives under (the managed
    /// app's label).
    pub application: ApplicationKey,
    /// The profile's name.
    pub name: ProfileName,
}
