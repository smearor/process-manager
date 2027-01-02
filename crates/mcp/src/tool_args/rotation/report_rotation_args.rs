//! `ReportRotationArgs` - arguments for the `report_rotation` tool.

use process_manager_model::InstanceId;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;
use smearor_rotation_model::RotationProperty;

/// Arguments for `report_rotation`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct ReportRotationArgs {
    /// Identifier of the reporting process.
    pub id: ProcessId,
    /// The contract instance the write targets - a D-Bus path
    /// segment (`[A-Za-z0-9_]`, at most 64 chars; other characters
    /// become `_`); absent selects the canonical surface.
    pub instance: Option<InstanceId>,
    /// The `io.smearor.Rotation1` properties the process reports as its
    /// actual state - e.g. `[{"rotation": 270.0}, {"fill": true}]`.
    pub properties: Vec<RotationProperty>,
}
