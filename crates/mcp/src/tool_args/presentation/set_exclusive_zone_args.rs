//! `SetExclusiveZoneArgs` - arguments for the `set_exclusive_zone` tool.

use process_manager_model::Label;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;
use smearor_commons_layer::ExclusiveZone;

/// Arguments for `set_exclusive_zone`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetExclusiveZoneArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `ExclusiveZone` - pixels reserved along the surface edges; `-2`
    /// asks for the automatic zone.
    pub exclusive_zone: ExclusiveZone,
}
