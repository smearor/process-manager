//! `SetNamedColorsArgs` - arguments for the `set_named_colors` tool.

use process_manager_model::InstanceId;
use process_manager_model::Label;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;
use smearor_theme_model::NamedColors;

/// Arguments for `set_named_colors`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetNamedColorsArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// The contract instance the write targets - a D-Bus path
    /// segment (`[A-Za-z0-9_]`, at most 64 chars; other characters
    /// become `_`); absent selects the canonical surface.
    pub instance: Option<InstanceId>,
    /// `NamedColors` - `name -> CSS color` overrides, e.g.
    /// `{"accent": "#dc0073"}`.
    pub colors: NamedColors,
}
