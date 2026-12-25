//! `StopProcessMutation`/`StopProcessesMutation` - the cynic fragments
//! for `mutation { process(id) { stop } }` / `processes(label) { stop }`.

use cynic::QueryFragment;
use serde::Deserialize;

use crate::selector::LabelVariablesFields;
use crate::selector::ProcessIdVariablesFields;

/// Selection marker for the `stop` field on `ProcessMutation`.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "ProcessMutation",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema"
)]
pub(crate) struct StopFields {
    /// `stop` field.
    stop: bool,
}

/// Root-field wrapper for `process(id) { stop }`.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "MutationRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema",
    variables = "ProcessIdVariables"
)]
pub(crate) struct StopProcessMutation {
    /// `process` field.
    #[arguments(id: $id)]
    process: StopFields,
}

/// Root-field wrapper for `processes(label) { stop }`.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "MutationRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema",
    variables = "LabelVariables"
)]
pub(crate) struct StopProcessesMutation {
    /// `processes` field.
    #[arguments(label: $label)]
    processes: Vec<StopFields>,
}

/// Decode target for `data.process`/`data.processes[*]`.
#[derive(Debug, Deserialize)]
pub(crate) struct StopReply {
    /// `stop` result.
    pub stop: bool,
}
