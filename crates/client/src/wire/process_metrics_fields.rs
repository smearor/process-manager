//! `ProcessMetricsFields` - selection fragment for the
//! `ProcessMetrics` object type.

use cynic::QueryFragment;

/// Selection fragment for the `ProcessMetrics` object type.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "ProcessMetrics",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema"
)]
pub(crate) struct ProcessMetricsFields {
    /// `cpuPercent` field.
    pub cpu_percent: Option<f64>,
    /// `pssBytes` field (`Int` is `i32` on the wire).
    pub pss_bytes: Option<i32>,
}
