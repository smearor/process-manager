//! `StartApplicationArgs` - remote spawn parameters for
//! `StartApplication`, where `command`/base `args` come from the
//! resolved `.desktop` entry instead of the client.

use crate::CommandWrapper;
use crate::Namespace;
use crate::PresentationConfig;
use crate::RotationConfig;
use crate::StartProcessArgs;
use crate::StdioConfig;
use crate::StyleConfig;
use crate::SurfaceConfig;
use crate::signal::KillSignal;
use serde::Deserialize;
use serde::Serialize;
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
    /// Optional argv wrapper - the daemon spawns
    /// `wrapper.command <wrapper.args> <entry.command> <entry.args>
    /// <args>` instead of the bare entry argv. Wrapper-specific flags
    /// (e.g. `smearor-wrot`'s `--rotation`/`--speed`) go into
    /// `wrapper.args`; the managed `rotation` attribute travels
    /// independently via `IO_SMEAROR_ROTATION_ROTATION`.
    pub wrapper: Option<CommandWrapper>,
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
    /// Spawn-time rotation contract - injected as `IO_SMEAROR_ROTATION_*`
    /// environment variables on every (re)start; the desired-state seed
    /// for the child's `io.smearor.Rotation1` contract. `rotation_arg`
    /// inside the group is argv mechanics: the daemon appends
    /// `<rotationArg> <degrees>` when both fields are set.
    pub rotation: Option<RotationConfig>,
    /// Spawn-time surface styling - injected as `IO_SMEAROR_SURFACE_*`
    /// environment variables; the desired-state seed for the child's
    /// `io.smearor.Surface1` contract.
    pub surface: Option<SurfaceConfig>,
    /// Spawn-time theme styling - injected as `IO_SMEAROR_STYLE_*`
    /// environment variables; the desired-state seed for the child's
    /// `io.smearor.Style1` contract.
    pub style: Option<StyleConfig>,
    /// Spawn-time surface presentation - injected as
    /// `IO_SMEAROR_PRESENTATION_*` environment variables; the
    /// desired-state seed for the child's `io.smearor.Presentation1`
    /// contract.
    pub presentation: Option<PresentationConfig>,
}

impl StartApplicationArgs {
    /// Combines the client overrides with the `.desktop` entry's
    /// `command` and `args` into spawn parameters - client `args`
    /// append after the entry's arguments, and a [`CommandWrapper`]
    /// prefixes the whole argv (`wrapper.command <wrapper.args>
    /// <entry.command> <entry.args> <client args>`).
    ///
    /// `rotation.rotation_arg` placement: without a wrapper the flag
    /// lands at the end of argv (`spawn_internal` appends it); **with**
    /// a wrapper it belongs to the wrapper, so it is inserted right
    /// after `wrapper.args` - appending it at the end would leak it
    /// into the inner application's argv.
    pub fn into_start_args(self, command: String, mut args: Vec<String>) -> StartProcessArgs {
        let mut rotation = self.rotation;
        let (command, mut args) = match self.wrapper {
            Some(wrapper) => {
                let mut wrapped = wrapper.args;
                if let Some(config) = &mut rotation
                    && let (Some(value), Some(flag)) = (config.rotation, config.rotation_arg.take())
                {
                    wrapped.push(flag);
                    wrapped.push(value.degrees().to_string());
                }
                wrapped.push(command);
                wrapped.append(&mut args);
                (wrapper.command, wrapped)
            }
            None => (command, args),
        };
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
            rotation,
            surface: self.surface,
            style: self.style,
            presentation: self.presentation,
        }
    }
}
