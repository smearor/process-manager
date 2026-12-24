use std::collections::HashMap;

use async_graphql::InputObject;
use async_graphql::Json;
use process_manager_engine::ProcessConfig;
use process_manager_model::KillSignal;
use process_manager_model::Namespace;
use process_manager_model::Rotation;
use process_manager_model::StartProcessArgs;
use process_manager_model::StdioConfig;

/// Spawn parameters for `startProcess` - a subset of [`ProcessConfig`]
/// covering the fields a remote client can meaningfully set; socket
/// wiring, supervisor strategies and dependencies stay config-file
/// territory and take the engine defaults.
#[derive(InputObject)]
pub struct ProcessConfigInput {
    /// Optional label namespace - the registered process label becomes
    /// `"<namespace>:<label>"`, isolating a consumer's process groups
    /// inside the daemon's shared table.
    pub namespace: Option<Namespace>,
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
    /// Initial view orientation for tabletop applications - a snapped
    /// quarter turn (`{"QuarterTurn": "Deg90"}`) or a free angle
    /// (`{"Free": <radians>}`). The daemon injects it as
    /// `IO_SMEAROR_ROTATION_ROTATION` degrees on every spawn.
    pub rotation: Option<Rotation>,
    /// CLI flag through which the child accepts its rotation, e.g.
    /// `"--rotation"` - the daemon appends `<rotationArg> <degrees>` to
    /// the spawned argv when set together with `rotation`.
    pub rotation_arg: Option<String>,
}

impl From<ProcessConfigInput> for ProcessConfig {
    fn from(input: ProcessConfigInput) -> Self {
        // Delegate to the shared wire-args conversion - `ProcessConfigInput`
        // is the GraphQL shape of the model's `StartProcessArgs`.
        ProcessConfig::from(StartProcessArgs {
            namespace: input.namespace,
            command: input.command,
            args: input.args,
            env: input.env.map(|env| env.0),
            working_dir: input.working_dir,
            shell: input.shell,
            forked: input.forked,
            terminate_on_exit: input.terminate_on_exit,
            kill_signal: input.kill_signal,
            terminate_timeout_ms: input.terminate_timeout_ms,
            restart_on_exit: input.restart_on_exit,
            stdin: input.stdin,
            stdout: input.stdout,
            stderr: input.stderr,
            rotation: input.rotation,
            rotation_arg: input.rotation_arg,
        })
    }
}
