//! `Vec2IntFields` - selection fragment for the `Vec2Int` object
//! type.

use cynic::QueryFragment;

/// Selection fragment for the `Vec2Int` object type.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "Vec2Int",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema"
)]
pub(crate) struct Vec2IntFields {
    /// `x` field.
    pub x: i32,
    /// `y` field.
    pub y: i32,
}
