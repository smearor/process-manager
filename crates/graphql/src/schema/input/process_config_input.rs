use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;

use async_graphql::InputObject;
use async_graphql::Json;
use process_manager_engine::ProcessConfig;
use process_manager_model::KillSignal;
use process_manager_model::StdioConfig;

/// Spawn parameters for `startProcess` - a subset of [`ProcessConfig`]
/// covering the fields a remote client can meaningfully set; socket
/// wiring, supervisor strategies and dependencies stay config-file
/// territory and take the engine defaults.
#[derive(InputObject)]
pub struct ProcessConfigInput {
    /// The program to spawn (PATH-resolved or absolute).
    pub command: String,
    /// Command-line arguments.
    pub args: Option<Vec<String>>,
    /// Extra environment variables as a JSON object.
    pub env: Option<Json<HashMap<String, String>>>,
    /// Working directory for the child.
    pub working_dir: Option<String>,
    /// Spawn through the system shell.
    pub shell: Option<bool>,
    /// Double-fork so the process outlives the manager (daemon mode).
    pub forked: Option<bool>,
    /// Terminate the process when the owning consumer exits.
    pub terminate_on_exit: Option<bool>,
    /// Signal used for graceful termination (default `SIGTERM`).
    pub kill_signal: Option<KillSignal>,
    /// Grace period in milliseconds before escalating to `SIGKILL`.
    pub terminate_timeout_ms: Option<u64>,
    /// Restart the process automatically when it exits.
    pub restart_on_exit: Option<bool>,
    /// stdin wiring (default `INHERIT`).
    pub stdin: Option<StdioConfig>,
    /// stdout wiring (default `PIPED`).
    pub stdout: Option<StdioConfig>,
    /// stderr wiring (default `PIPED`).
    pub stderr: Option<StdioConfig>,
}

impl From<ProcessConfigInput> for ProcessConfig {
    fn from(input: ProcessConfigInput) -> Self {
        // Build with engine defaults, then overlay the fields the client
        // set - unset options keep the `ProcessConfig` builder defaults.
        let mut config = ProcessConfig::builder().command(input.command).build();
        if let Some(args) = input.args {
            config.args = args;
        }
        if let Some(env) = input.env {
            config.env = env.0;
        }
        if let Some(working_dir) = input.working_dir {
            config.working_dir = Some(PathBuf::from(working_dir));
        }
        if let Some(shell) = input.shell {
            config.shell = shell;
        }
        if let Some(forked) = input.forked {
            config.forked = forked;
        }
        if let Some(terminate_on_exit) = input.terminate_on_exit {
            config.terminate_on_exit = terminate_on_exit;
        }
        if let Some(kill_signal) = input.kill_signal {
            config.kill_signal = kill_signal;
        }
        if let Some(timeout) = input.terminate_timeout_ms {
            config.terminate_timeout = Duration::from_millis(timeout);
        }
        if let Some(restart_on_exit) = input.restart_on_exit {
            config.restart_on_exit = restart_on_exit;
        }
        if let Some(stdin) = input.stdin {
            config.stdin = stdin;
        }
        if let Some(stdout) = input.stdout {
            config.stdout = stdout;
        }
        if let Some(stderr) = input.stderr {
            config.stderr = stderr;
        }
        config
    }
}
