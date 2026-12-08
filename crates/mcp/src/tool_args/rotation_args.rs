//! `SetRotationArgs`/`SetRotationLabelArgs` - arguments for the
//! `set_rotation`, `set_rotation_label` and `get_rotation` tools.

use process_manager_model::Label;
use process_manager_model::ProcessId;
use process_manager_model::Rotation;
use schemars::JsonSchema;
use serde::Deserialize;

/// Arguments for `set_rotation`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetRotationArgs {
    /// Identifier of the process to rotate, as returned by
    /// `list_processes` or `start_process`.
    pub id: ProcessId,
    /// The new view orientation - a snapped turn (`{"QuarterTurn": "Deg90"}`)
    /// or a free angle (`{"Free": <radians>}`).
    pub rotation: Rotation,
}

/// Arguments for `set_rotation_label`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetRotationLabelArgs {
    /// The label whose processes are rotated.
    pub label: Label,
    /// The new view orientation - a snapped turn (`{"QuarterTurn": "Deg90"}`)
    /// or a free angle (`{"Free": <radians>}`).
    pub rotation: Rotation,
}
