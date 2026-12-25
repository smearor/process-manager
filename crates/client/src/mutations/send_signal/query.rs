//! `SendSignalMutation`/`SendSignalProcessesMutation` - the cynic
//! fragments for `process(id) { sendSignal }`/`processes(label) {
//! sendSignal }`.

use cynic::QueryFragment;
use serde::Deserialize;

use crate::mutations::send_signal::variables::SendSignalIdVariablesFields;
use crate::mutations::send_signal::variables::SendSignalLabelVariablesFields;

/// Selection marker for the `sendSignal` field on `ProcessMutation`
/// under an id selector - carries the `signal` argument.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "ProcessMutation",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema",
    variables = "SendSignalIdVariables"
)]
pub(crate) struct SendSignalIdFields {
    /// `sendSignal` field.
    #[arguments(signal: $signal)]
    send_signal: bool,
}

/// Selection marker for the `sendSignal` field on `ProcessMutation`
/// under a label selector.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "ProcessMutation",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema",
    variables = "SendSignalLabelVariables"
)]
pub(crate) struct SendSignalLabelFields {
    /// `sendSignal` field.
    #[arguments(signal: $signal)]
    send_signal: bool,
}

/// Root-field wrapper for `process(id) { sendSignal(signal) }`.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "MutationRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema",
    variables = "SendSignalIdVariables"
)]
pub(crate) struct SendSignalMutation {
    /// `process` field.
    #[arguments(id: $id)]
    process: SendSignalIdFields,
}

/// Root-field wrapper for `processes(label) { sendSignal(signal) }`.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "MutationRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema",
    variables = "SendSignalLabelVariables"
)]
pub(crate) struct SendSignalProcessesMutation {
    /// `processes` field.
    #[arguments(label: $label)]
    processes: Vec<SendSignalLabelFields>,
}

/// Decode target for `data.process`/`data.processes[*]`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SendSignalReply {
    /// `sendSignal` result.
    pub send_signal: bool,
}
