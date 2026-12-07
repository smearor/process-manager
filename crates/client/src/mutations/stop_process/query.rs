//! `StopProcessMutation` - the cynic fragment for `stopProcess`.

use cynic::QueryFragment;

use crate::selector::ProcessSelectorFields;

/// Root-field wrapper for the `stopProcess` mutation.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "MutationRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema",
    variables = "ProcessSelector"
)]
pub(crate) struct StopProcessMutation {
    /// `stopProcess` field.
    #[arguments(id: $id, label: $label)]
    stop_process: bool,
}
