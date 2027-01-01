//! `SetRotationArgs` - arguments for the `set_rotation` tool.

use process_manager_model::Label;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;
use smearor_commons_geometry::Rotation;

/// Arguments for `set_rotation`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetRotationArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// The new view orientation - a snapped turn (`{"QuarterTurn": "Deg90"}`)
    /// or a free angle (`{"Free": <radians>}`).
    pub rotation: Rotation,
}
