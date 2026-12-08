//! `StartApplicationToolArgs` - arguments for the `start_application`
//! tool.

use process_manager_model::Label;
use process_manager_model::StartApplicationArgs;
use schemars::JsonSchema;
use serde::Deserialize;

/// Arguments for `start_application` - the process group label, the
/// `.desktop` entry to resolve and the optional spawn overrides.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct StartApplicationToolArgs {
    /// The label the spawned process is registered under - groups
    /// processes for `stop_label`/`restart_label` operations.
    pub label: Label,
    /// The `.desktop` entry to launch: a filesystem path, a
    /// desktop-file id (e.g. `"firefox"`) or a display name - resolved
    /// against the daemon's application inventory.
    pub desktop_file: String,
    /// Spawn parameters; unset fields keep the engine defaults and the
    /// `.desktop` entry supplies `command`/base `args`.
    pub config: StartApplicationArgs,
}
