//! `ApplyContractProfileArgs` - arguments for the
//! `apply_contract_profile` tool.

use process_manager_model::Label;
use process_manager_model::ProfileName;
use schemars::JsonSchema;
use serde::Deserialize;

/// Arguments for `apply_contract_profile`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct ApplyContractProfileArgs {
    /// The label selecting both the profile's application directory
    /// and the target processes.
    pub label: Label,
    /// The profile's name within the application directory.
    pub name: ProfileName,
}
