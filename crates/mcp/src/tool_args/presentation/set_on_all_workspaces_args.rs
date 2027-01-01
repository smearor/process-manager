//! `SetOnAllWorkspacesArgs` - arguments for the `set_on_all_workspaces` tool.

use process_manager_model::Label;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;

/// Arguments for `set_on_all_workspaces`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetOnAllWorkspacesArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `OnAllWorkspaces` - the desired all-workspaces pick.
    pub on_all_workspaces: bool,
}
