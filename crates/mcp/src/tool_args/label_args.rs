//! `LabelArgs` - arguments for tools selecting a process group by label.

use process_manager_model::Label;
use schemars::JsonSchema;
use serde::Deserialize;

/// Arguments for `stop_label` and `restart_label`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct LabelArgs {
    /// The label whose processes the operation applies to.
    pub label: Label,
}
