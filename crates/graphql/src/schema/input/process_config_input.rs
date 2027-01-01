use smearor_presentation_model::PresentationConfig;
use smearor_rotation_model::RotationConfig;
use smearor_theme_model::StyleConfig;
use smearor_translucency_model::SurfaceConfig;
use std::collections::HashMap;

use async_graphql::InputObject;
use async_graphql::Json;
use process_manager_engine::ProcessConfig;
use process_manager_model::KillSignal;
use process_manager_model::Namespace;
use process_manager_model::ProfileName;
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
    /// Spawn-time rotation contract as a `RotationConfig` JSON object -
    /// injected as `IO_SMEAROR_ROTATION_*` environment variables; the
    /// desired-state seed for the child's `io.smearor.Rotation1`
    /// contract. `rotation` inside the group takes a snapped quarter
    /// turn (`{"QuarterTurn": "Deg90"}`) or a free angle
    /// (`{"Free": <radians>}`).
    pub rotation: Option<Json<RotationConfig>>,
    /// CLI flag through which the child accepts its rotation, e.g.
    /// `"--rotation"` - argv mechanics, not a contract property:
    /// appended as `<rotationArg> <degrees>` to the spawned argv when
    /// `rotation.rotation` is also set.
    pub rotation_arg: Option<String>,
    /// Spawn-time surface styling as a `SurfaceConfig` JSON object -
    /// injected as `IO_SMEAROR_SURFACE_*` environment variables; the
    /// desired-state seed for the child's `io.smearor.Surface1`
    /// contract.
    pub surface: Option<Json<SurfaceConfig>>,
    /// Spawn-time theme styling as a `StyleConfig` JSON object -
    /// injected as `IO_SMEAROR_STYLE_*` environment variables; the
    /// desired-state seed for the child's `io.smearor.Style1` contract.
    pub style: Option<Json<StyleConfig>>,
    /// Spawn-time surface presentation as a `PresentationConfig` JSON
    /// object - injected as `IO_SMEAROR_PRESENTATION_*` environment
    /// variables; the desired-state seed for the child's
    /// `io.smearor.Presentation1` contract.
    pub presentation: Option<Json<PresentationConfig>>,
    /// Contract profile resolved at spawn - the daemon loads the
    /// profile stored under the process's label and merges it into the
    /// four `*Config` sections (explicit input fields win; the profile
    /// fills only unset fields).
    pub contract_profile: Option<ProfileName>,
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
            rotation_arg: input.rotation_arg,
            stdin: input.stdin,
            stdout: input.stdout,
            stderr: input.stderr,
            rotation: input.rotation.map(|rotation| rotation.0),
            surface: input.surface.map(|surface| surface.0),
            style: input.style.map(|style| style.0),
            presentation: input.presentation.map(|presentation| presentation.0),
            contract_profile: input.contract_profile,
        })
    }
}
