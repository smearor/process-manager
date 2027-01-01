//! `SetKeyboardInteractivityArgs` - arguments for the `set_keyboard_interactivity` tool.

use process_manager_model::Label;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;
use smearor_commons_layer::KeyboardInteractivity;

/// Arguments for `set_keyboard_interactivity`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetKeyboardInteractivityArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `KeyboardInteractivity` - `none`, `exclusive` or `on-demand`.
    pub keyboard_interactivity: KeyboardInteractivity,
}
