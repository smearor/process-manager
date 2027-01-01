//! `SetAnchorsArgs` - arguments for the `set_anchors` tool.

use process_manager_model::Label;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;
use smearor_commons_layer::Anchors;

/// Arguments for `set_anchors`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetAnchorsArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `Anchors` - the edges the layer surface docks to
    /// (`["top","left"]` wire-name list).
    pub anchors: Anchors,
}
