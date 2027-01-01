//! `SetBackgroundArgs` - arguments for the `set_background` tool.

use process_manager_model::Label;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;
use smearor_commons_color::Alpha;

/// Arguments for `set_background`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetBackgroundArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `BackgroundColor` - CSS color of the surface backdrop.
    pub color: String,
    /// `BackgroundOpacity` - opacity of the surface backdrop.
    pub opacity: Alpha,
}
