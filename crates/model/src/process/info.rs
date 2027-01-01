use crate::config::Label;
use crate::config::ProcessConfig;
use crate::process::BusName;
use crate::process::ContractInstance;
#[cfg(feature = "async-graphql")]
use crate::process::ContractInstanceView;
use crate::process::InstanceId;
use crate::process::ProcessId;
use crate::process::ProcessState;
use crate::process::SmearorInterface;
use crate::process::SpawnSequence;
use crate::process::SpawnedAt;
#[cfg(feature = "async-graphql")]
use crate::process::contract_fields::ContractFields;
#[cfg(feature = "async-graphql")]
use crate::process::contracts_view::ContractsView;
#[cfg(feature = "async-graphql")]
use crate::process::presentation_fields::PresentationFields;
#[cfg(feature = "async-graphql")]
use crate::process::rotation_fields::RotationFields;
#[cfg(feature = "async-graphql")]
use crate::process::style_fields::StyleFields;
#[cfg(feature = "async-graphql")]
use crate::process::surface_fields::SurfaceFields;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Rotation;
use smearor_presentation_model::PresentationReport;
use smearor_rotation_model::RotationReport;
use smearor_theme_model::StyleReport;
use smearor_translucency_model::SurfaceReport;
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

    /// Live mirror of `io.smearor.Rotation1`'s read-only
    /// `SupportedProperties` - filled from `GetAll`,
    /// `PropertiesChanged` and `ReportRotation`; `#[serde(default)]`
    /// keeps older daemons' responses decodable.
    #[serde(default)]
    #[cfg_attr(feature = "async-graphql", graphql(skip))]
    pub rotation_report: RotationReport,

    /// Live mirror of `io.smearor.Presentation1`'s read-only properties
    /// (`IsLayer`/`Namespace`) - filled from `GetAll`,
    /// `PropertiesChanged` and `ReportPresentation`; `#[serde(default)]`
    /// keeps older daemons' responses decodable.
    #[serde(default)]
    #[cfg_attr(feature = "async-graphql", graphql(skip))]
    pub presentation_report: PresentationReport,

    /// Live mirror of `io.smearor.Style1`'s read-only
    /// `KnownColorNames` - filled from `GetAll`, `PropertiesChanged`
    /// and `ReportStyle`; `#[serde(default)]` keeps older daemons'
    /// responses decodable.
    #[serde(default)]
    #[cfg_attr(feature = "async-graphql", graphql(skip))]
    pub style_report: StyleReport,

    /// Live mirror of `io.smearor.Surface1`'s read-only
    /// `ClickThroughRegion` - filled from `GetAll`,
    /// `PropertiesChanged` and `ReportSurface`; `#[serde(default)]`
    /// keeps older daemons' responses decodable.
    #[serde(default)]
    #[cfg_attr(feature = "async-graphql", graphql(skip))]
    pub surface_report: SurfaceReport,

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

    /// `true` for a process adopted via D-Bus service discovery instead
    /// of spawned by the manager - its `config` is synthesized from
    /// `/proc/<pid>` (`cmdline`, `cwd`, `environ`), it cannot be
    /// (re)started and it leaves the list when its bus name is
    /// released. `default` keeps older daemons' responses decodable.
    #[serde(default)]
    pub external: bool,

    /// The well-known bus name the process was discovered under -
    /// `None` for managed processes.
    #[serde(default)]
    pub bus_name: Option<BusName>,

    /// Live contract state of the process's named instances -
    /// populated by the D-Bus discovery, holds named instances only
    /// (`id != None`); an empty vec is today's single-instance
    /// semantics where the flat fields above are the whole contract
    /// state. `default` keeps older daemons' responses decodable.
    #[serde(default)]
    #[cfg_attr(feature = "async-graphql", graphql(skip))]
    pub instances: Vec<ContractInstance>,
}

impl ProcessInfo {
    /// The live entry of instance `id`, when present.
    pub fn instance(&self, id: &InstanceId) -> Option<&ContractInstance> {
        self.instances.iter().find(|entry| &entry.id == id)
    }

    /// Mutable variant of [`Self::instance`].
    pub fn instance_mut(&mut self, id: &InstanceId) -> Option<&mut ContractInstance> {
        self.instances.iter_mut().find(|entry| &entry.id == id)
    }

    /// The mutable live entry of `id`, creating an empty one for
    /// unknown ids - report ingest on an unseen instance records the
    /// first observation rather than dropping it.
    pub fn instance_or_insert(&mut self, id: &InstanceId) -> &mut ContractInstance {
        let index = match self.instances.iter().position(|entry| &entry.id == id) {
            Some(index) => index,
            None => {
                self.instances.push(ContractInstance::new(id.clone()));
                self.instances.len() - 1
            }
        };
        &mut self.instances[index]
    }

    /// The field slice over the canonical desired/live slots - the
    /// `Process` contract resolvers delegate to it.
    #[cfg(feature = "async-graphql")]
    fn contract_fields(&self) -> ContractFields<'_> {
        ContractFields {
            rotation: RotationFields {
                desired: self.config.rotation.as_ref(),
                report: Some(&self.rotation_report),
            },
            style: StyleFields {
                desired: self.config.style.as_ref(),
                report: Some(&self.style_report),
            },
            surface: SurfaceFields {
                desired: self.config.surface.as_ref(),
                report: Some(&self.surface_report),
            },
            presentation: PresentationFields {
                desired: self.config.presentation.as_ref(),
                report: Some(&self.presentation_report),
            },
        }
    }
}

/// `config` is skipped by the `SimpleObject` derive (`Arc` and the
/// `PathBuf`/`HashMap`-carrying `ProcessConfig` are not GraphQL types)
/// and served by this resolver as serialized JSON instead.
///
/// The remaining resolvers expose the contract surface nested under
/// `contracts` - `process(id) { contracts { style { colorScheme } } }`
/// style access, per-contract scoped so prefix collisions cannot
/// occur.
#[cfg(feature = "async-graphql")]
#[async_graphql::ComplexObject]
impl ProcessInfo {
    /// The configuration the process was spawned with, as JSON.
    async fn config(&self) -> async_graphql::Json<ProcessConfig> {
        async_graphql::Json(self.config.as_ref().clone())
    }

    /// The process's named contract instances - each live
    /// `ContractInstance` joined over `id` with its desired
    /// `InstanceConfig` from `config.instances` (`None`-desired
    /// resolvers for ids pm never recorded).
    async fn instances(&self) -> Vec<ContractInstanceView> {
        self.instances
            .iter()
            .map(|live| ContractInstanceView::new(live, self.config.instance(&live.id)))
            .collect()
    }

    /// The nested view over the four contract sets - the same shape
    /// `ContractInstanceView.contracts` exposes, so clients traverse
    /// `process.contracts.surface` and `instance.contracts.surface`
    /// identically.
    async fn contracts(&self) -> ContractsView<'_> {
        self.contract_fields().contracts()
    }
}
