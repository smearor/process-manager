//! `StartProcessVariables` - the variables for `startProcess`.

use cynic::QueryVariables;
use process_manager_model::Label;
use process_manager_model::StartProcessArgs;

/// Variables for `startProcess(label:, input:)`.
#[derive(Debug, Clone, QueryVariables)]
#[cynic(schema_module = "process_manager_model::schema", rename_all = "camelCase")]
pub(crate) struct StartProcessVariables {
    /// The label the process runs under.
    pub label: Label,
    /// Spawn parameters - `StartProcessArgs` serializes as
    /// `ProcessConfigInput`.
    pub input: StartProcessArgs,
}
