//! `RectIntFields` - selection fragment for the `RectInt` object
//! type; the `SurfaceRegion` rectangles decode through serde, this
//! only carries the selection.

use crate::wire::Vec2IntFields;
use cynic::QueryFragment;

/// Selection fragment for the `RectInt` object type - the
/// `SurfaceRegion` rectangles decode through serde, this only
/// carries the selection.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "RectInt",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema"
)]
pub(crate) struct RectIntFields {
    /// `min` field.
    pub min: Vec2IntFields,
    /// `size` field.
    pub size: Vec2IntFields,
}
