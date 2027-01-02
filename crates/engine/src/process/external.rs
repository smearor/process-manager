//! `ExternalProcess` - a smearor process adopted via D-Bus service
//! discovery instead of spawned by the manager.

use crate::process::impl_contract_slots;
use crate::process::procfs::ProcIdentity;
use crate::process::procfs::ProcStats;
use process_manager_model::BusName;
use process_manager_model::ContractInstance;
use process_manager_model::Label;
use process_manager_model::ProcessConfig;
use process_manager_model::ProcessId;
use process_manager_model::ProcessInfo;
use process_manager_model::ProcessMetrics;
use process_manager_model::ProcessState;
use process_manager_model::SpawnSequence;
use process_manager_model::SpawnedAt;
use smearor_presentation_model::PresentationReport;
use smearor_rotation_model::RotationReport;
use smearor_theme_model::StyleReport;
use smearor_translucency_model::SurfaceReport;
use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Instant;

/// A discovered external process - an application not spawned by the
/// `ProcessManager` that serves `io.smearor.*` contracts on its own
/// well-known bus name.
///
/// Externals enter the list when the session-bus discovery sees their
/// name and leave it when the name is released - there is no `Child`
/// handle, no spawn config and no restart policy; the `config` is
/// synthesized once at adoption from `/proc/<pid>` (`cmdline`, `cwd`,
/// `environ`).
#[derive(Debug)]
pub struct ExternalProcess {
    /// Unique identifier assigned by the `ProcessManager`.
    pub id: ProcessId,

    /// The PID resolved via `GetConnectionUnixProcessID`.
    pub pid: u32,

    /// The process's command line (for error reporting).
    pub program_name: String,

    /// The label derived from the bus name's last segment
    /// (`io.smearor.NewsFlash` -> `NewsFlash`).
    pub label: Label,

    /// The configuration synthesized from `/proc/<pid>` at adoption.
    pub config: Arc<ProcessConfig>,

    /// The well-known bus name the process was discovered under -
    /// drives the label and the display; stays stable even as
    /// sibling names come and go.
    pub bus_name: BusName,

    /// Every well-known bus name the process currently owns - a
    /// smearor app can hold several (`io.smearor.memo` beside
    /// `io.smearor.memo.Board`); the entry lives until the last one
    /// is released.
    pub bus_names: BTreeSet<BusName>,

    /// Epoch time the process started (`/proc` `btime` + `starttime`).
    pub spawned_at: Option<SpawnedAt>,

    /// CPU sampling state for [`ExternalProcess::sample_metrics`] -
    /// the previous `/proc` reading the next sample deltas against.
    pub cpu_sample: Option<(u64, Instant)>,

    /// The mirrored `Rotation1` live report (`SupportedProperties`) -
    /// fed by `apply_rotation_report` from the child's
    /// `PropertiesChanged` stream, same as managed processes.
    pub rotation_report: RotationReport,

    /// The mirrored `Style1` live report (`KnownColorNames`).
    pub style_report: StyleReport,

    /// The mirrored `Surface1` live report (`ClickThroughRegion`).
    pub surface_report: SurfaceReport,

    /// The mirrored `Presentation1` live report.
    pub presentation_report: PresentationReport,

    /// Named contract instances discovered under
    /// `/io/smearor/<Contract>/<segment>` - report ingest on an
    /// unseen instance grows the entry, same as managed processes.
    pub instances: Vec<ContractInstance>,
}

impl ExternalProcess {
    /// Builds the adoption entry - `identity` carries the `/proc`
    /// reads; `id` comes from the manager's id space.
    pub(crate) fn new(id: ProcessId, pid: u32, bus_name: BusName, identity: ProcIdentity) -> Self {
        // `command` keeps argv[0] so "Pfad"/"Program" stay accurate;
        // `program_name` mirrors the full command line for error
        // reporting, matching what `start()` records.
        let program_name = std::iter::once(&identity.command).chain(&identity.args).cloned().collect::<Vec<_>>().join(" ");
        let label = bus_name
            .as_str()
            .rsplit('.')
            .next()
            .filter(|segment| !segment.is_empty())
            .unwrap_or(bus_name.as_str());
        let mut config = ProcessConfig::builder().command(identity.command).build();
        config.args = identity.args;
        config.env = identity.env;
        config.working_dir = identity.working_dir;
        Self {
            id,
            pid,
            program_name,
            label: Label::new(label),
            config: Arc::new(config),
            bus_name: bus_name.clone(),
            bus_names: BTreeSet::from([bus_name]),
            spawned_at: identity.spawned_at_ms.map(SpawnedAt::new),
            cpu_sample: None,
            rotation_report: RotationReport::default(),
            instances: Vec::new(),
            style_report: StyleReport::default(),
            surface_report: SurfaceReport::default(),
            presentation_report: PresentationReport::default(),
        }
    }

    /// Samples `/proc/<pid>` utilization - delegates to
    /// [`ProcStats::sample_metrics`] with this process's pid and delta
    /// window, identical to managed processes.
    pub fn sample_metrics(&mut self) -> ProcessMetrics {
        ProcStats::sample_metrics(self.pid, &mut self.cpu_sample)
    }
}

impl_contract_slots!(ExternalProcess);

impl From<&ExternalProcess> for ProcessInfo {
    /// Adopted externals are `Running` while their bus name is held -
    /// they leave the list when the name is released, so no other
    /// state is ever reported.
    fn from(process: &ExternalProcess) -> Self {
        Self {
            id: process.id,
            pid: process.pid,
            program_name: process.program_name.clone(),
            label: process.label.clone(),
            terminate_on_exit: false,
            config: Arc::clone(&process.config),
            rotation: None,
            state: ProcessState::Running,
            spawn_sequence: SpawnSequence::new(0),
            spawned_at: process.spawned_at,
            restart_count: 0,
            capabilities: Vec::new(),
            rotation_report: process.rotation_report.clone(),
            presentation_report: process.presentation_report.clone(),
            style_report: process.style_report.clone(),
            surface_report: process.surface_report.clone(),
            external: true,
            bus_name: Some(process.bus_name.clone()),
            instances: process.instances.clone(),
        }
    }
}
