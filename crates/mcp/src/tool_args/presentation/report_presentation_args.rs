//! `ReportPresentationArgs` - arguments for the `report_presentation` tool.

use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;
use smearor_presentation_model::PresentationProperty;

/// Arguments for `report_presentation`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct ReportPresentationArgs {
    /// Identifier of the reporting process.
    pub id: ProcessId,
    /// The `io.smearor.Presentation1` properties the process reports as
    /// its actual state - e.g. `[{"isLayer": true},
    /// {"namespace": "dock"}]`; read-only properties refresh the
    /// mirrored live state only.
    pub properties: Vec<PresentationProperty>,
}
