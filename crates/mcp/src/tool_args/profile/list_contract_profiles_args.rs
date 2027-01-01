//! `ListContractProfilesArgs` - arguments for the
//! `list_contract_profiles` tool.

use process_manager_model::ApplicationKey;
use schemars::JsonSchema;
use serde::Deserialize;

/// Arguments for `list_contract_profiles`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct ListContractProfilesArgs {
    /// The application directory to list (the managed app's label).
    pub application: ApplicationKey,
}
