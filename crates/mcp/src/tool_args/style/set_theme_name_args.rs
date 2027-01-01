//! `SetThemeNameArgs` - arguments for the `set_theme_name` tool.

use process_manager_model::Label;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;
use smearor_theme_model::ThemeName;

/// Arguments for `set_theme_name`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetThemeNameArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `ThemeName` - the requested `gtk-theme-name`.
    pub name: ThemeName,
}
