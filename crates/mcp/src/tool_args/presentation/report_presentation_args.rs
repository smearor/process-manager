//! `ReportPresentationArgs` - arguments for the `report_presentation` tool.

use process_manager_model::InstanceId;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;
use smearor_presentation_model::PresentationProperty;

/// Arguments for `report_presentation`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct ReportPresentationArgs {
    /// Identifier of the reporting process.
    pub id: ProcessId,
    /// The contract instance the write targets - a D-Bus path
    /// segment (`[A-Za-z0-9_]`, at most 64 chars; other characters
    /// become `_`); absent selects the canonical surface.
    pub instance: Option<InstanceId>,
    /// The `io.smearor.Presentation1` properties the process reports as
    /// its actual state - e.g. `[{"isLayer": true},
    /// {"namespace": "dock"}]`; read-only properties refresh the
    /// mirrored live state only.
    pub properties: Vec<PresentationProperty>,
}
