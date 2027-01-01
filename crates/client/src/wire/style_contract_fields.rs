//! `StyleContractFields` - selection fragment for the
//! `StyleContractView` object type (the `Style1` live-report
//! getters).

use cynic::QueryFragment;

/// Selection fragment for the `StyleContractView` object type - the
/// `Style1` live-report getters.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "StyleContractView",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema"
)]
pub(crate) struct StyleContractFields {
    /// `knownColorNames` field - folded into `ProcessInfo::style_report`.
    pub known_color_names: Option<Vec<String>>,
    /// `supportedProperties` field - folded into `style_report`.
    pub supported_properties: Option<Vec<String>>,
}
