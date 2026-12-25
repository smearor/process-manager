//! `RestartProcessMutation`/`RestartProcessesMutation` - the cynic
//! fragments for `process(id) { restart }`/`processes(label) { restart }`.

use cynic::QueryFragment;
use process_manager_model::ProcessId;
use serde::Deserialize;

use crate::selector::LabelVariablesFields;
use crate::selector::ProcessIdVariablesFields;

/// Selection marker for the `restart` field on `ProcessMutation`.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "ProcessMutation",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema"
)]
pub(crate) struct RestartFields {
    /// `restart` field - the new `ProcessId`.
    restart: ProcessId,
}

/// Root-field wrapper for `process(id) { restart }`.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "MutationRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema",
    variables = "ProcessIdVariables"
)]
pub(crate) struct RestartProcessMutation {
    /// `process` field.
    #[arguments(id: $id)]
    process: RestartFields,
}

/// Root-field wrapper for `processes(label) { restart }`.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "MutationRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema",
    variables = "LabelVariables"
)]
pub(crate) struct RestartProcessesMutation {
    /// `processes` field.
    #[arguments(label: $label)]
    processes: Vec<RestartFields>,
}

/// Decode target for `data.process`/`data.processes[*]`.
#[derive(Debug, Deserialize)]
pub(crate) struct RestartReply {
    /// `restart` result - the new `ProcessId`.
    pub restart: ProcessId,
}
