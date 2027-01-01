//! `DesktopApplicationFields` - selection fragment for the
//! `DesktopApplication` object type.

use cynic::QueryFragment;

/// Selection fragment for the `DesktopApplication` object type.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "DesktopApplication",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema"
)]
pub(crate) struct DesktopApplicationFields {
    /// `name` field.
    pub name: String,
    /// `command` field.
    pub command: String,
    /// `args` field.
    pub args: Vec<String>,
    /// `icon` field.
    pub icon: Option<String>,
}
