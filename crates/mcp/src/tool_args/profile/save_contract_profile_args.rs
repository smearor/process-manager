//! `SaveContractProfileArgs` - arguments for the
//! `save_contract_profile` tool.

use process_manager_model::ProcessId;
use process_manager_model::ProfileName;
use schemars::JsonSchema;
use serde::Deserialize;

/// Arguments for `save_contract_profile`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SaveContractProfileArgs {
    /// Identifier of the process whose desired contract state is
    /// captured.
    pub id: ProcessId,
    /// The profile's name within the process's application directory.
    pub name: ProfileName,
}
