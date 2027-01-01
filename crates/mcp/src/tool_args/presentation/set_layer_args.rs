//! `SetLayerArgs` - arguments for the `set_layer` tool.

use process_manager_model::Label;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;
use smearor_commons_layer::SmearorLayer;

/// Arguments for `set_layer`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetLayerArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `Layer` - `background`, `bottom`, `top` or `overlay`; only
    /// effective on layer surfaces.
    pub layer: SmearorLayer,
}
