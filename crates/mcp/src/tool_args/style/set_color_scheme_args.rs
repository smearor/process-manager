//! `SetColorSchemeArgs` - arguments for the `set_color_scheme` tool.

use process_manager_model::InstanceId;
use process_manager_model::Label;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;
use smearor_theme_model::ColorScheme;

/// Arguments for `set_color_scheme`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetColorSchemeArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// The contract instance the write targets - a D-Bus path
    /// segment (`[A-Za-z0-9_]`, at most 64 chars; other characters
    /// become `_`); absent selects the canonical surface.
    pub instance: Option<InstanceId>,
    /// `ColorScheme` - the requested color scheme (`"default"`,
    /// `"prefer-light"`, `"prefer-dark"`, `"force-light"`,
    /// `"force-dark"`).
    pub scheme: ColorScheme,
}
