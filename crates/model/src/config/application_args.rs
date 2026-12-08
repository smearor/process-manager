//! `StartApplicationArgs` - remote spawn parameters for
//! `StartApplication`, where `command`/base `args` come from the
//! resolved `.desktop` entry instead of the client.

use crate::Namespace;
use crate::StartProcessArgs;
use crate::StdioConfig;
use crate::signal::KillSignal;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Rotation;
use std::collections::HashMap;

/// Spawn parameters accepted by `StartApplication` - the
/// [`StartProcessArgs`] surface minus `command`/`args`, which the
/// daemon resolves from the `.desktop` entry. Every `Option` field that
/// is `None` keeps the [`crate::ProcessConfig`] builder default.
///
/// Carried as a JSON document on transports that cannot express the
/// shape natively (D-Bus).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
pub struct StartApplicationArgs {
    /// Optional label namespace - interfaces compose the registered
    /// process label as `"<namespace>:<label>"`, isolating a consumer's
    /// process groups inside the daemon's shared table.
    pub namespace: Option<Namespace>,
    /// Extra arguments appended after the `.desktop` entry's own
    /// arguments (e.g. a URL or document to open).
    pub args: Option<Vec<String>>,
    /// Extra environment variables merged into the child environment.
    pub env: Option<HashMap<String, String>>,
    /// Working directory for the child.
    pub working_dir: Option<String>,
    /// Spawn through the system shell.
    pub shell: Option<bool>,
    /// Double-fork so the process outlives the manager (daemon mode).
    pub forked: Option<bool>,
    /// Terminate the process when the owning consumer exits.
    pub terminate_on_exit: Option<bool>,
    /// Signal used for graceful termination.
    pub kill_signal: Option<KillSignal>,
    /// Grace period in milliseconds before escalating to `SIGKILL`.
    pub terminate_timeout_ms: Option<u64>,
    /// Restart the process automatically when it exits.
    pub restart_on_exit: Option<bool>,
    /// stdin wiring.
    pub stdin: Option<StdioConfig>,
    /// stdout wiring.
    pub stdout: Option<StdioConfig>,
    /// stderr wiring.
    pub stderr: Option<StdioConfig>,
    /// Initial view orientation for tabletop applications - the typed
    /// commons `Rotation` (snapped `QuarterTurn`/`SixthTurn`/`EighthTurn`
    /// or `Free`). The daemon injects it as `PROCESS_MANAGER_ROTATION`
    /// degrees on every spawn and keeps it across restarts.
    pub rotation: Option<Rotation>,
    /// CLI flag through which the child accepts its rotation, e.g.
    /// `"--rotation"` - the daemon appends `<rotation_arg> <degrees>` to
    /// the spawned argv when set together with `rotation`.
    pub rotation_arg: Option<String>,
}

impl StartApplicationArgs {
    /// Combines the client overrides with the `.desktop` entry's
    /// `command` and `args` into spawn parameters - client `args`
    /// append after the entry's arguments.
    pub fn into_start_args(self, command: String, mut args: Vec<String>) -> StartProcessArgs {
        if let Some(mut extra) = self.args {
            args.append(&mut extra);
        }
        StartProcessArgs {
            namespace: self.namespace,
            command,
            args: Some(args),
            env: self.env,
            working_dir: self.working_dir,
            shell: self.shell,
            forked: self.forked,
            terminate_on_exit: self.terminate_on_exit,
            kill_signal: self.kill_signal,
            terminate_timeout_ms: self.terminate_timeout_ms,
            restart_on_exit: self.restart_on_exit,
            stdin: self.stdin,
            stdout: self.stdout,
            stderr: self.stderr,
            rotation: self.rotation,
            rotation_arg: self.rotation_arg,
        }
    }
}
