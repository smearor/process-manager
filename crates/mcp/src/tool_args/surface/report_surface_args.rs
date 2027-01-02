//! `ReportSurfaceArgs` - arguments for the `report_surface` tool.

use process_manager_model::InstanceId;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;
use smearor_translucency_model::SurfaceProperty;

/// Arguments for `report_surface`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct ReportSurfaceArgs {
    /// Identifier of the reporting process.
    pub id: ProcessId,
    /// The contract instance the write targets - a D-Bus path
    /// segment (`[A-Za-z0-9_]`, at most 64 chars; other characters
    /// become `_`); absent selects the canonical surface.
    pub instance: Option<InstanceId>,
    /// The `io.smearor.Surface1` properties the process reports as its
    /// actual state - e.g. `[{"backgroundOpacity": 0.5}]`.
    pub properties: Vec<SurfaceProperty>,
}
