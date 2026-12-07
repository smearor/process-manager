//! `RestartProcessMutation` - the cynic fragment for `restartProcess`.

use cynic::QueryFragment;
use process_manager_model::ProcessId;

use crate::selector::ProcessSelectorFields;

/// Root-field wrapper for the `restartProcess` mutation.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "MutationRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema",
    variables = "ProcessSelector"
)]
pub(crate) struct RestartProcessMutation {
    /// `restartProcess` field - the new `ProcessId`s.
    #[arguments(id: $id, label: $label)]
    restart_process: Vec<ProcessId>,
}
