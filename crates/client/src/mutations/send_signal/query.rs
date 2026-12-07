//! `SendSignalMutation` - the cynic fragment for `sendSignal`.

use cynic::QueryFragment;

use crate::mutations::send_signal::variables::SendSignalVariablesFields;

/// Root-field wrapper for the `sendSignal` mutation.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "MutationRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema",
    variables = "SendSignalVariables"
)]
pub(crate) struct SendSignalMutation {
    /// `sendSignal` field.
    #[arguments(signal: $signal, id: $id, label: $label)]
    send_signal: bool,
}
