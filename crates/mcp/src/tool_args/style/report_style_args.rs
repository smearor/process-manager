//! `ReportStyleArgs` - arguments for the `report_style` tool.

use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;
use smearor_theme_model::StyleProperty;

/// Arguments for `report_style`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct ReportStyleArgs {
    /// Identifier of the reporting process.
    pub id: ProcessId,
    /// The `io.smearor.Style1` properties the process reports as its
    /// actual state - e.g. `[{"themeName": "Adwaita-dark"}]`.
    pub properties: Vec<StyleProperty>,
}
