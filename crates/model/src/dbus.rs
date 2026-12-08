//! D-Bus client proxy for `io.smearor.ProcessManager1`.
//!
//! `#[zbus::proxy]` generates a typed client stub for the daemon's session
//! bus interface - the counterpart to the server-side `#[zbus::interface]`
//! implementation in `process-manager-dbus`. Consumers only need
//! `process-manager-model` with the `zbus` feature plus `zbus` itself.
//!
//! Method and signal names mirror the server interface; zbus maps the
//! snake_case Rust names to the PascalCase D-Bus members.
//!
//! # Example
//!
//! ```no_run
//! # async fn example() -> zbus::Result<()> {
//! use futures_lite::StreamExt;
//! use process_manager_model::dbus::ProcessManagerProxy;
//!
//! let connection = zbus::Connection::session().await?;
//! let proxy = ProcessManagerProxy::new(&connection).await?;
//! let mut stream = proxy.receive_process_stopped().await?;
//! while let Some(signal) = stream.next().await {
//!     let args = signal.args()?;
//!     println!("process {} exited", args.data().id);
//! }
//! # Ok(())
//! # }
//! ```

use crate::Label;
use crate::ProcessEventData;
use crate::ProcessId;
use crate::Signal;
use zbus::fdo;

/// Well-known session bus name of the process-manager daemon.
pub const BUS_NAME: &str = "io.smearor.ProcessManager";

/// Object path at which the daemon serves the interface.
pub const OBJECT_PATH: &str = "/io/smearor/ProcessManager";

/// D-Bus interface name served by the daemon.
pub const INTERFACE_NAME: &str = "io.smearor.ProcessManager1";

/// Typed client stub for `io.smearor.ProcessManager1`.
///
/// `config_json` parameters carry a `serde_json` serialization of
/// [`StartProcessArgs`](crate::StartProcessArgs); `list_processes` and
/// `list_applications` return JSON arrays of
/// [`ProcessInfo`](crate::ProcessInfo) and
/// [`DesktopApplication`](crate::DesktopApplication) respectively.
#[zbus::proxy(
    interface = "io.smearor.ProcessManager1",
    default_service = "io.smearor.ProcessManager",
    default_path = "/io/smearor/ProcessManager"
)]
pub trait ProcessManager {
    /// Spawns a new process under `label`; `config_json` is the serialized
    /// `StartProcessArgs`. Returns the assigned `ProcessId`.
    async fn start_process(&self, label: Label, config_json: &str) -> fdo::Result<ProcessId>;

    /// Resolves a `.desktop` entry (path, desktop-file id or display
    /// name) and spawns it under `label`; `config_json` is the
    /// serialized `StartApplicationArgs`. Returns the `ProcessId`.
    async fn start_application(&self, label: Label, desktop_file: &str, config_json: &str) -> fdo::Result<ProcessId>;

    /// Stops the process `id` - signals, waits, escalates to `SIGKILL`.
    async fn stop_process(&self, id: ProcessId) -> fdo::Result<()>;

    /// Restarts the process `id`; returns the new `ProcessId`.
    async fn restart_process(&self, id: ProcessId) -> fdo::Result<ProcessId>;

    /// Delivers `signal` (variant name, e.g. `"SIGUSR_1"`) to the process `id`.
    async fn send_signal(&self, id: ProcessId, signal: Signal) -> fdo::Result<()>;

    /// Delivers `signal` to every process under `label`.
    async fn send_signal_label(&self, label: Label, signal: Signal) -> fdo::Result<()>;

    /// Stops every process running under `label`.
    async fn stop_label(&self, label: Label) -> fdo::Result<()>;

    /// Restarts every process under `label`; returns the new `ProcessId`s.
    async fn restart_label(&self, label: Label) -> fdo::Result<Vec<ProcessId>>;

    /// Sets the view orientation of process `id` to `degrees`;
    /// emits `ProcessRotationChanged`.
    async fn set_rotation(&self, id: ProcessId, degrees: f64) -> fdo::Result<()>;

    /// Sets the view orientation of every process under `label` to
    /// `degrees`; returns the affected `ProcessId`s.
    async fn set_rotation_label(&self, label: Label, degrees: f64) -> fdo::Result<Vec<ProcessId>>;

    /// A process reports its own view orientation (e.g. a wrapper after
    /// a rotation gesture) - same engine operation as `SetRotation`,
    /// expressing actual state rather than a requested target.
    async fn report_rotation(&self, id: ProcessId, degrees: f64) -> fdo::Result<()>;

    /// The current view orientation of process `id` in degrees - `None`
    /// when the process has no rotation or does not exist.
    async fn get_rotation(&self, id: ProcessId) -> fdo::Result<Option<f64>>;

    /// Returns the process table as a JSON array of `ProcessInfo`.
    async fn list_processes(&self) -> fdo::Result<String>;

    /// Returns the daemon's desktop application inventory as a JSON array of
    /// `DesktopApplication`.
    async fn list_applications(&self) -> fdo::Result<String>;

    /// Asks the daemon to shut down - terminates all managed processes first.
    async fn shutdown(&self) -> fdo::Result<()>;

    /// A process was spawned.
    #[zbus(signal)]
    fn process_spawned(&self, data: ProcessEventData) -> zbus::Result<()>;

    /// A process was observed running (health check or restart follow-up).
    #[zbus(signal)]
    fn process_running(&self, data: ProcessEventData) -> zbus::Result<()>;

    /// A process exited cleanly with exit code zero.
    #[zbus(signal)]
    fn process_stopped(&self, data: ProcessEventData) -> zbus::Result<()>;

    /// A process exited with a non-zero exit code or by signal.
    #[zbus(signal)]
    fn process_crashed(&self, data: ProcessEventData) -> zbus::Result<()>;

    /// A process was restarted - the new run supersedes the old `ProcessId`.
    #[zbus(signal)]
    fn process_restarted(&self, data: ProcessEventData) -> zbus::Result<()>;

    /// A process reached the terminal `Failed` state.
    #[zbus(signal)]
    fn process_failed(&self, data: ProcessEventData) -> zbus::Result<()>;

    /// A signal was delivered to a process via `SendSignal`.
    #[zbus(signal)]
    fn process_signal_sent(&self, data: ProcessEventData) -> zbus::Result<()>;

    /// A process's view rotation changed via `SetRotation` -
    /// `degrees` is the new orientation.
    #[zbus(signal)]
    fn process_rotation_changed(&self, data: ProcessEventData, degrees: f64) -> zbus::Result<()>;

    /// A health check reported a running process as failed.
    #[zbus(signal)]
    fn process_health_check_failed(&self, data: ProcessEventData) -> zbus::Result<()>;

    /// The daemon's broadcast stream lagged - `skipped` events were dropped
    /// and subscribers should re-read `ListProcesses`.
    #[zbus(signal)]
    fn process_lagged(&self, skipped: u64) -> zbus::Result<()>;
}
