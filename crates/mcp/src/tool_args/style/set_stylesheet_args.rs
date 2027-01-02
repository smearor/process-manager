//! `SetStylesheetArgs` - arguments for the `set_stylesheet` tool.

use process_manager_model::InstanceId;
use process_manager_model::Label;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;
use smearor_theme_model::Stylesheet;

/// Arguments for `set_stylesheet`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetStylesheetArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// The contract instance the write targets - a D-Bus path
    /// segment (`[A-Za-z0-9_]`, at most 64 chars; other characters
    /// become `_`); absent selects the canonical surface.
    pub instance: Option<InstanceId>,
    /// `Stylesheet` - inline CSS for the child's dedicated provider;
    /// `""` removes it.
    pub css: Stylesheet,
}
