use crate::config::Label;
use crate::config::ProcessConfig;
use crate::process::ProcessId;
use crate::process::ProcessState;
use crate::process::SmearorInterface;
use crate::process::SpawnSequence;
use crate::process::SpawnedAt;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Rotation;
use std::sync::Arc;

/// A lightweight snapshot of a managed process.
///
/// Contains metadata only - no `Child` handle. Returned by inspection methods
/// like `get_by_label()`. Cannot be used for `is_running()`, `wait()`, or
/// signal operations; use `stop()` / `stop_label()` for process control.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::SimpleObject), graphql(complex, name = "Process"))]
#[must_use]
pub struct ProcessInfo {
    /// Unique identifier assigned by the `ProcessManager`.
    pub id: ProcessId,

    /// The PID of the child process.
    pub pid: u32,

    /// The program name (for error reporting).
    pub program_name: String,

    /// The label under which this process was started (for grouped operations).
    pub label: Label,

    /// Whether to terminate this process when the `ProcessManager` is dropped.
    pub terminate_on_exit: bool,

    /// The configuration this process was started with.
    #[cfg_attr(feature = "async-graphql", graphql(skip))]
    pub config: Arc<ProcessConfig>,

    /// The process's current view orientation - mirrors
    /// `config.rotation`, updated by `SetRotation`; `#[serde(default)]`
    /// keeps older daemons' responses decodable.
    #[serde(default)]
    pub rotation: Option<Rotation>,

    /// The current lifecycle state of this process.
    ///
    /// This is a snapshot taken at the time of the `ProcessInfo` creation.
    /// It may be stale if the process has since changed state.
    pub state: ProcessState,

    /// The spawn sequence number of this process.
    ///
    /// Used by `RestForOne` strategy to determine start order.
    pub spawn_sequence: SpawnSequence,

    /// Wall-clock time the current incarnation was spawned (epoch
    /// milliseconds); refreshed on every restart. `None` while the
    /// process waits on dependencies - nothing has spawned yet.
    /// Clients derive uptime as `now - spawned_at`.
    pub spawned_at: Option<SpawnedAt>,

    /// Consecutive restarts performed for this process - `0` for
    /// processes without `restart_on_exit` and until the first crash.
    /// `default` keeps older daemons' responses (no `restartCount`)
    /// decodable.
    #[serde(default)]
    pub restart_count: u32,

    /// The `io.smearor.*` contracts the process currently serves on its
    /// own bus name - populated by the D-Bus discovery, empty for
    /// non-integrating processes and in snapshots taken below the
    /// interface layer (the engine builds `ProcessInfo` without bus
    /// knowledge). `default` keeps older daemons' responses decodable.
    #[serde(default)]
    pub capabilities: Vec<SmearorInterface>,
}

/// `config` is skipped by the `SimpleObject` derive (`Arc` and the
/// `PathBuf`/`HashMap`-carrying `ProcessConfig` are not GraphQL types)
/// and served by this resolver as serialized JSON instead.
#[cfg(feature = "async-graphql")]
#[async_graphql::ComplexObject]
impl ProcessInfo {
    /// The configuration the process was spawned with, as JSON.
    async fn config(&self) -> async_graphql::Json<ProcessConfig> {
        async_graphql::Json(self.config.as_ref().clone())
    }
}
