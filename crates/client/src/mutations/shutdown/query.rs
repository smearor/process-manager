//! `ShutdownMutation` - the cynic fragment for `shutdown`.

use cynic::QueryFragment;

/// Root-field wrapper for the `shutdown` mutation.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "MutationRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema"
)]
pub(crate) struct ShutdownMutation {
    /// `shutdown` field.
    shutdown: bool,
}
