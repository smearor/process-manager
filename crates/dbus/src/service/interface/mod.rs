//! `#[interface]` impls for the daemon's D-Bus wire surface, split by
//! contract domain:
//!
//! - [`self`] (this module) - `io.smearor.ProcessManager1`: lifecycle
//!   methods (`StartProcess`, `StopProcess`, `SendSignal`, `ListProcesses`,
//!   `Shutdown`, ...) plus the lifecycle and synthetic signals.
//! - [`rotation`] - `io.smearor.ProcessManager1.Rotation`: the
//!   `io.smearor.Rotation1` property setters/report plus
//!   `ProcessRotationChanged`.
//! - [`surface`] - `io.smearor.ProcessManager1.Surface`: the
//!   `io.smearor.Surface1` property setters/report plus
//!   `ProcessSurfaceChanged`.
//! - [`style`] - `io.smearor.ProcessManager1.Style`: the
//!   `io.smearor.Style1` property setters/report plus
//!   `ProcessStyleChanged`.
//! - [`presentation`] - `io.smearor.ProcessManager1.Presentation`: the
//!   `io.smearor.Presentation1` property setters/report plus
//!   `ProcessPresentationChanged`.
//!
//! Method bodies dispatch [`ControlCommand`]s through the
//! [`EngineHandle`](process_manager_runtime::EngineHandle) and await
//! their replies; `#[zbus(signal)]` declarations carry the typed
//! [`ProcessEventData`] payload of each
//! [`DomainEvent`](process_manager_model::DomainEvent) variant plus the
//! synthetic `ProcessLagged` notice. Complex payloads (`StartProcess`
//! config, `ListProcesses`/`ListApplications` results) travel as JSON
//! strings, since `ProcessConfig`/`ProcessInfo` cannot be D-Bus structs
//! (`PathBuf`, `HashMap`, `Socket`, `Arc`).

mod presentation;
mod rotation;
mod style;
mod surface;

use crate::DbusError;
use crate::service::ProcessManagerService;
use process_manager_model::Label;
use process_manager_model::ProcessEventData;
use process_manager_model::ProcessId;
use process_manager_model::Signal;
use process_manager_model::StartApplicationArgs;
use process_manager_model::StartProcessArgs;
use process_manager_runtime::CommandReply;
use process_manager_runtime::ControlCommand;
use smearor_theme_model::NamedColors;
use std::collections::BTreeMap;
use std::collections::HashMap;
use zbus::OwnedVariant;
use zbus::fdo;
use zbus::interface;
use zbus::object_server::SignalEmitter;

#[interface(name = "io.smearor.ProcessManager1")]
impl ProcessManagerService {
    /// Spawns a process under `label`; `config_json` is a JSON document
    /// matching `StartProcessArgs` (only `command` is required). Returns
    /// the assigned `ProcessId`.
    async fn start_process(&self, label: Label, config_json: &str) -> fdo::Result<ProcessId> {
        let args: StartProcessArgs = serde_json::from_str(config_json).map_err(|error| DbusError::InvalidConfig(error.to_string()))?;
        let label = Label::scoped(args.namespace.as_ref(), label.as_str());
        let CommandReply { command, reply } = ControlCommand::start(label, args.into());
        self.dispatch(command, reply).await
    }

    /// Resolves a `.desktop` entry (`desktop_file` accepts a path, a
    /// desktop-file id like `"firefox"`, or a display name) and spawns
    /// it under `label`; `config_json` is a JSON document matching
    /// `StartApplicationArgs` (all fields optional - the entry supplies
    /// `command` and the base `args`). Returns the assigned `ProcessId`.
    async fn start_application(&self, label: Label, desktop_file: &str, config_json: &str) -> fdo::Result<ProcessId> {
        let args: StartApplicationArgs = serde_json::from_str(config_json).map_err(|error| DbusError::InvalidConfig(error.to_string()))?;
        let application = process_manager_applications::find(desktop_file)
            .ok_or_else(|| fdo::Error::InvalidArgs(format!("unknown or unlaunchable desktop application: {desktop_file}")))?;
        let label = Label::scoped(args.namespace.as_ref(), label.as_str());
        let CommandReply { command, reply } = ControlCommand::start(label, args.into_start_args(application.command, application.args).into());
        self.dispatch(command, reply).await
    }

    /// Stops the process `id` - signals, waits, escalates to `SIGKILL`.
    async fn stop_process(&self, id: ProcessId) -> fdo::Result<()> {
        let CommandReply { command, reply } = ControlCommand::stop(id);
        self.dispatch(command, reply).await
    }

    /// Restarts the process `id`, returning the new `ProcessId`.
    async fn restart_process(&self, id: ProcessId) -> fdo::Result<ProcessId> {
        let CommandReply { command, reply } = ControlCommand::restart(id);
        self.dispatch(command, reply).await
    }

    /// Delivers `signal` (variant name, e.g. `"SIGUSR_1"`) to the process
    /// `id`; emits a `ProcessSignalSent` signal.
    async fn send_signal(&self, id: ProcessId, signal: Signal) -> fdo::Result<()> {
        let CommandReply { command, reply } = ControlCommand::send_signal(id, signal);
        self.dispatch(command, reply).await
    }

    /// Delivers `signal` to every process under `label`; emits one
    /// `ProcessSignalSent` signal per process.
    async fn send_signal_label(&self, label: Label, signal: Signal) -> fdo::Result<()> {
        let CommandReply { command, reply } = ControlCommand::send_signal_label(label, signal);
        self.dispatch(command, reply).await
    }

    /// Stops every process under `label`.
    async fn stop_label(&self, label: Label) -> fdo::Result<()> {
        let CommandReply { command, reply } = ControlCommand::stop_label(label);
        self.dispatch(command, reply).await
    }

    /// Restarts every process under `label`, returning the new
    /// `ProcessId`s.
    async fn restart_label(&self, label: Label) -> fdo::Result<Vec<ProcessId>> {
        let CommandReply { command, reply } = ControlCommand::restart_label(label);
        self.dispatch(command, reply).await
    }

    /// All managed processes with their current state, as a JSON array
    /// of `ProcessInfo` documents.
    async fn list_processes(&self) -> fdo::Result<String> {
        let mut processes = self.handle().snapshot().state;
        for info in &mut processes {
            info.capabilities = self.services().capabilities(info.id);
        }
        serde_json::to_string(&processes).map_err(|error| DbusError::EngineRejected(error.to_string()).into())
    }

    /// Desktop applications installed on the daemon's host - the XDG
    /// `Type=Application` `.desktop` entries as a JSON array of
    /// `DesktopApplication` documents (`name`, `command`, `args`,
    /// `icon`); the D-Bus counterpart of the GraphQL `applications`
    /// query.
    async fn list_applications(&self) -> fdo::Result<String> {
        serde_json::to_string(&process_manager_applications::scan()).map_err(|error| DbusError::EngineRejected(error.to_string()).into())
    }

    /// Shuts the engine runtime down - the daemon then stops all managed
    /// processes and exits.
    async fn shutdown(&self) -> fdo::Result<()> {
        self.handle()
            .send_command(ControlCommand::Shutdown)
            .await
            .map_err(|_| DbusError::ChannelClosed)?;
        self.remote_shutdown().notify_one();
        Ok(())
    }

    /// A process was spawned.
    #[zbus(signal)]
    pub async fn process_spawned(emitter: &SignalEmitter<'_>, data: &ProcessEventData) -> zbus::Result<()>;

    /// A process reached the `Running` state.
    #[zbus(signal)]
    pub async fn process_running(emitter: &SignalEmitter<'_>, data: &ProcessEventData) -> zbus::Result<()>;

    /// A process exited cleanly.
    #[zbus(signal)]
    pub async fn process_stopped(emitter: &SignalEmitter<'_>, data: &ProcessEventData) -> zbus::Result<()>;

    /// A process exited with a non-zero exit code or by signal.
    #[zbus(signal)]
    pub async fn process_crashed(emitter: &SignalEmitter<'_>, data: &ProcessEventData) -> zbus::Result<()>;

    /// A process entered `Restarting` - scheduled for automatic restart.
    #[zbus(signal)]
    pub async fn process_restarted(emitter: &SignalEmitter<'_>, data: &ProcessEventData) -> zbus::Result<()>;

    /// A process reached the terminal `Failed` state.
    #[zbus(signal)]
    pub async fn process_failed(emitter: &SignalEmitter<'_>, data: &ProcessEventData) -> zbus::Result<()>;

    /// A signal was delivered to a process via `SendSignal`.
    #[zbus(signal)]
    pub async fn process_signal_sent(emitter: &SignalEmitter<'_>, data: &ProcessEventData) -> zbus::Result<()>;

    /// A health check reported a running process as failed.
    #[zbus(signal)]
    pub async fn process_health_check_failed(emitter: &SignalEmitter<'_>, data: &ProcessEventData) -> zbus::Result<()>;

    /// The broadcast stream lagged - `skipped` events were dropped and
    /// subscribers should re-read `ListProcesses`. Synthetic interface
    /// signal, never produced by the engine itself.
    #[zbus(signal)]
    pub async fn process_lagged(emitter: &SignalEmitter<'_>, skipped: u64) -> zbus::Result<()>;
}

/// Converts a `a{sv}` report value into the wire-string form the typed
/// `*Property::from_wire` parsers consume - the inverse of the
/// forwarder's `OwnedVariant` encoding: `b`/`d`/`t`/`s` stringify
/// directly, `a{ss}` maps go through the shared [`NamedColors`] codec.
/// Other container types have no contract property and decode to `None`.
pub(super) fn report_value(value: &OwnedVariant) -> Option<String> {
    let value = value.clone();
    if let Ok(flag) = bool::try_from(value.clone()) {
        Some(flag.to_string())
    } else if let Ok(number) = f64::try_from(value.clone()) {
        Some(number.to_string())
    } else if let Ok(number) = u64::try_from(value.clone()) {
        Some(number.to_string())
    } else if let Ok(text) = String::try_from(value.clone()) {
        Some(text)
    } else if let Ok(map) = HashMap::<String, String>::try_from(value) {
        Some(NamedColors::from(map.into_iter().collect::<BTreeMap<_, _>>()).to_string())
    } else {
        None
    }
}
