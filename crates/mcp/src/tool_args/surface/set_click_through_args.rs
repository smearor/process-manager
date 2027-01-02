//! `SetClickThroughArgs` - arguments for the `set_click_through` tool.

use process_manager_model::InstanceId;
use process_manager_model::Label;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;

/// Arguments for `set_click_through`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetClickThroughArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// The contract instance the write targets - a D-Bus path
    /// segment (`[A-Za-z0-9_]`, at most 64 chars; other characters
    /// become `_`); absent selects the canonical surface.
    pub instance: Option<InstanceId>,
    /// `ClickThrough` - pass input through the surface to windows below.
    pub enabled: bool,
}
