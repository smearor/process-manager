//! `ProcessEventFields` - selection fragment for the `ProcessEvent`
//! object type.

use crate::wire::ProcessEventDataFields;
use crate::wire::ProcessMetricsFields;
use cynic::QueryFragment;
use process_manager_model::EventKind;

/// Selection fragment for the `ProcessEvent` object type.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "ProcessEvent",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema"
)]
pub(crate) struct ProcessEventFields {
    /// `kind` field.
    pub kind: EventKind,
    /// `skipped` field (`LAGGED` only).
    pub skipped: Option<i32>,
    /// `data` field (`null` on `LAGGED`).
    pub data: Option<ProcessEventDataFields>,
    /// `metrics` field (`METRICS` only).
    pub metrics: Option<ProcessMetricsFields>,
}
