//! `SetChildBackgroundArgs` - arguments for the `set_child_background` tool.

use process_manager_model::Label;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;
use smearor_commons_color::Alpha;

/// Arguments for `set_child_background`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetChildBackgroundArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `ChildBackgroundColor` - CSS color of the child backdrop.
    pub color: String,
    /// `ChildBackgroundOpacity` - opacity of the child backdrop.
    pub opacity: Alpha,
}
