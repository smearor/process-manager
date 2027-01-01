//! `SurfaceContractFields` - selection fragment for the
//! `SurfaceContractView` object type (the `Surface1` live-report
//! getters).

use crate::wire::RectIntFields;
use cynic::QueryFragment;

/// Selection fragment for the `SurfaceContractView` object type -
/// the `Surface1` live-report getters.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "SurfaceContractView",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema"
)]
pub(crate) struct SurfaceContractFields {
    /// `supportedProperties` field - folded into
    /// `ProcessInfo::surface_report`.
    pub supported_properties: Option<Vec<String>>,
    /// `clickThroughRegion` field - folded into `surface_report`.
    pub click_through_region: Option<Vec<RectIntFields>>,
}
