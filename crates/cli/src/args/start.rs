//! `StartArgs` - `start` command arguments, mapped onto
//! `StartProcessArgs` (the remote spawn-parameter subset).

use process_manager_client::model::KillSignal;
use process_manager_client::model::Label;
use process_manager_client::model::Namespace;
use process_manager_client::model::ProfileName;
use process_manager_client::model::StartProcessArgs;
use process_manager_client::model::StdioConfig;
use smearor_commons_geometry::Rotation;
use smearor_rotation_model::RotationConfig;

use crate::parse;

/// `start [--label L] [options] <command> [args...]` - spawn a process.
#[derive(Debug, clap::Args)]
pub struct StartArgs {
    /// Process label (default: the command's base name); groups
    /// processes for `stop --label`/`events --label`.
    #[arg(long)]
    pub label: Option<String>,
    /// Label namespace - the daemon registers the process as
    /// `"<namespace>:<label>"`, isolating this consumer's group.
    #[arg(long)]
    pub namespace: Option<Namespace>,
    /// Environment variable `KEY=VALUE` for the child (repeatable).
    #[arg(long, value_parser = parse::env_pair)]
    pub env: Vec<(String, String)>,
    /// Working directory for the child.
    #[arg(long)]
    pub cwd: Option<String>,
    /// Spawn through the system shell.
    #[arg(long)]
    pub shell: bool,
    /// Double-fork so the process outlives the manager (daemon mode).
    #[arg(long)]
    pub forked: bool,
    /// Terminate the process when the owning consumer exits.
    #[arg(long)]
    pub terminate_on_exit: bool,
    /// Signal used for graceful termination (`SIGTERM`, `SIGKILL`, ...).
    #[arg(long, value_parser = parse::kill_signal)]
    pub kill_signal: Option<KillSignal>,
    /// Grace period in milliseconds before escalating to `SIGKILL`.
    #[arg(long)]
    pub terminate_timeout_ms: Option<u64>,
    /// Restart the process automatically when it exits.
    #[arg(long)]
    pub restart: bool,
    /// stdin wiring: `NULL`, `INHERIT` or `PIPED`.
    #[arg(long, value_parser = parse::stdio)]
    pub stdin: Option<StdioConfig>,
    /// stdout wiring: `NULL`, `INHERIT` or `PIPED`.
    #[arg(long, value_parser = parse::stdio)]
    pub stdout: Option<StdioConfig>,
    /// stderr wiring: `NULL`, `INHERIT` or `PIPED`.
    #[arg(long, value_parser = parse::stdio)]
    pub stderr: Option<StdioConfig>,
    /// View orientation in degrees for tabletop applications - the daemon
    /// injects it as `IO_SMEAROR_ROTATION_ROTATION` into the child
    /// environment and keeps it across restarts.
    #[arg(long, value_parser = parse::rotation)]
    pub rotation: Option<Rotation>,
    /// CLI flag through which the child accepts its rotation (e.g.
    /// `--rotation-arg "--rotation"`) - appended as `<flag> <degrees>`
    /// to the spawned argv when `--rotation` is also set.
    #[arg(long)]
    pub rotation_arg: Option<String>,
    /// Contract profile resolved at spawn - the daemon merges the
    /// profile stored under the process's label into the contract
    /// config sections (explicit flags win over profile values).
    #[arg(long)]
    pub profile: Option<ProfileName>,
    /// The command plus its arguments (everything after the first
    /// positional goes to the child verbatim - use `--` to separate
    /// flag-looking arguments).
    #[arg(required = true, trailing_var_arg = true, allow_hyphen_values = true)]
    pub command: Vec<String>,
}

impl StartArgs {
    /// The effective label: `--label` or the command's base name.
    pub fn label(&self) -> Label {
        self.label
            .clone()
            .or_else(|| self.command.first().map(|command| command.rsplit('/').next().unwrap_or(command).to_string()))
            .map(Label::new)
            .unwrap_or_else(|| Label::new("unnamed"))
    }

    /// Maps the flags onto the client's [`StartProcessArgs`] - the
    /// first positional becomes `command`, the rest `args`.
    pub fn to_start_args(&self) -> StartProcessArgs {
        let mut positional = self.command.iter();
        StartProcessArgs {
            namespace: self.namespace.clone(),
            command: positional.next().cloned().unwrap_or_default(),
            args: Some(positional.cloned().collect()),
            env: parse::env_map(&self.env),
            working_dir: self.cwd.clone(),
            shell: self.shell.then_some(true),
            forked: self.forked.then_some(true),
            terminate_on_exit: self.terminate_on_exit.then_some(true),
            kill_signal: self.kill_signal,
            terminate_timeout_ms: self.terminate_timeout_ms,
            restart_on_exit: self.restart.then_some(true),
            stdin: self.stdin,
            stdout: self.stdout,
            stderr: self.stderr,
            rotation: self.rotation.map(|rotation| RotationConfig {
                rotation: Some(rotation),
                ..Default::default()
            }),
            rotation_arg: self.rotation_arg.clone(),
            surface: None,
            style: None,
            presentation: None,
            contract_profile: self.profile.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Command + trailing args split, flag defaults stay `None`.
    #[test]
    fn maps_positional_command_and_flags() {
        let args = StartArgs {
            label: None,
            namespace: None,
            env: vec![("A".into(), "1".into())],
            cwd: Some("/tmp".into()),
            shell: false,
            forked: false,
            terminate_on_exit: true,
            kill_signal: None,
            terminate_timeout_ms: Some(1500),
            restart: false,
            stdin: None,
            stdout: Some(StdioConfig::Piped),
            stderr: None,
            rotation: None,
            rotation_arg: None,
            profile: None,
            command: vec!["/usr/bin/sleep".into(), "60".into()],
        };
        let mapped = args.to_start_args();
        assert_eq!(mapped.command, "/usr/bin/sleep");
        assert_eq!(mapped.args.as_deref(), Some(&["60".to_string()][..]));
        assert_eq!(mapped.env.as_ref().and_then(|env| env.get("A")), Some(&"1".to_string()));
        assert_eq!(mapped.terminate_on_exit, Some(true));
        assert_eq!(mapped.terminate_timeout_ms, Some(1500));
        assert_eq!(mapped.restart_on_exit, None);
        // Label falls back to the command's base name.
        assert_eq!(args.label().as_str(), "sleep");
    }
}
