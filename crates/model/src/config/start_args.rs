use crate::Namespace;
use crate::ProcessConfig;
use crate::StdioConfig;
use crate::profile::ProfileName;
use crate::signal::KillSignal;
use serde::Deserialize;
use serde::Serialize;
use smearor_presentation_model::PresentationConfig;
use smearor_rotation_model::RotationConfig;
use smearor_theme_model::StyleConfig;
use smearor_translucency_model::SurfaceConfig;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;

/// Spawn parameters accepted by remote interfaces (`StartProcess`) - a
/// serializable subset of [`ProcessConfig`] covering the fields a remote
/// client can meaningfully set.
///
/// Socket wiring, supervisor strategies and dependencies stay config-file
/// territory and take the engine defaults; every `Option` field that is
/// `None` keeps the [`ProcessConfig`] builder default. Carried as a JSON
/// document on transports that cannot express the shape natively (D-Bus).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
pub struct StartProcessArgs {
    /// Optional label namespace - interfaces compose the registered
    /// process label as `"<namespace>:<label>"`, isolating a consumer's
    /// process groups inside the daemon's shared table. Purely
    /// label-side metadata: it does not map into [`ProcessConfig`].
    pub namespace: Option<Namespace>,
    /// The program to spawn (PATH-resolved or absolute).
    pub command: String,
    /// Command-line arguments.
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
    /// Spawn-time rotation contract - injected as `IO_SMEAROR_ROTATION_*`
    /// environment variables on every (re)start; the desired-state seed
    /// for the child's `io.smearor.Rotation1` contract.
    pub rotation: Option<RotationConfig>,
    /// CLI flag through which the child accepts its rotation, e.g.
    /// `"--rotation"` - argv mechanics, not a contract property: the
    /// daemon appends `<rotationArg> <degrees>` when `rotation.rotation`
    /// is also set.
    pub rotation_arg: Option<String>,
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
    /// Contract profile resolved at spawn - the daemon loads the
    /// profile stored under the process's label and merges it into the
    /// four `*Config` sections (explicit config fields win; the profile
    /// fills only `None` fields). `None` (the default) resolves
    /// nothing.
    pub contract_profile: Option<ProfileName>,
}

impl From<StartProcessArgs> for ProcessConfig {
    fn from(args: StartProcessArgs) -> Self {
        // Build with engine defaults, then overlay the fields the client
        // set - unset options keep the `ProcessConfig` builder defaults.
        let mut config = ProcessConfig::builder().command(args.command).build();
        if let Some(arguments) = args.args {
            config.args = arguments;
        }
        if let Some(env) = args.env {
            config.env = env;
        }
        if let Some(working_dir) = args.working_dir {
            config.working_dir = Some(PathBuf::from(working_dir));
        }
        if let Some(shell) = args.shell {
            config.shell = shell;
        }
        if let Some(forked) = args.forked {
            config.forked = forked;
        }
        if let Some(terminate_on_exit) = args.terminate_on_exit {
            config.terminate_on_exit = terminate_on_exit;
        }
        if let Some(kill_signal) = args.kill_signal {
            config.kill_signal = kill_signal;
        }
        if let Some(timeout) = args.terminate_timeout_ms {
            config.terminate_timeout = Duration::from_millis(timeout);
        }
        if let Some(restart_on_exit) = args.restart_on_exit {
            config.restart_on_exit = restart_on_exit;
        }
        if let Some(stdin) = args.stdin {
            config.stdin = stdin;
        }
        if let Some(stdout) = args.stdout {
            config.stdout = stdout;
        }
        if let Some(stderr) = args.stderr {
            config.stderr = stderr;
        }
        if let Some(rotation) = args.rotation {
            config.rotation = Some(rotation);
        }
        if let Some(rotation_arg) = args.rotation_arg {
            config.rotation_arg = Some(rotation_arg);
        }
        if let Some(surface) = args.surface {
            config.surface = Some(surface);
        }
        if let Some(style) = args.style {
            config.style = Some(style);
        }
        if let Some(presentation) = args.presentation {
            config.presentation = Some(presentation);
        }
        config.contract_profile = args.contract_profile;
        config
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unset_fields_keep_process_config_defaults() {
        let args = StartProcessArgs {
            command: "sleep".to_string(),
            args: Some(vec!["5".to_string()]),
            ..Default::default()
        };
        let config = ProcessConfig::from(args);
        assert_eq!(config.command, "sleep");
        assert_eq!(config.args, vec!["5".to_string()]);
        assert_eq!(config.terminate_timeout, Duration::from_millis(2_000));
        assert!(!config.forked);
        assert!(!config.restart_on_exit);
        assert_eq!(config.stderr, StdioConfig::Piped);
    }

    #[test]
    fn json_roundtrip_deserializes_sparse_documents() {
        let args: StartProcessArgs = serde_json::from_str(r#"{"command":"sleep","args":["5"],"forked":true}"#).unwrap();
        assert_eq!(args.command, "sleep");
        assert_eq!(args.forked, Some(true));
        assert!(args.kill_signal.is_none());
    }
}
