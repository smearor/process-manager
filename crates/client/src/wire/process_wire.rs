//! `ProcessWire` - decode target for one `process`/`processes`
//! payload, folded back into [`ProcessInfo`] by `From`.

use crate::wire::ContractInstanceWire;
use crate::wire::ContractsWire;
use process_manager_model::BusName;
use process_manager_model::Label;
use process_manager_model::ProcessConfig;
use process_manager_model::ProcessId;
use process_manager_model::ProcessInfo;
use process_manager_model::ProcessState;
use process_manager_model::SmearorInterface;
use process_manager_model::SpawnSequence;
use process_manager_model::SpawnedAt;
use serde::Deserialize;
use std::sync::Arc;

/// Decode target for one `process`/`processes` payload - mirrors the
/// `ProcessFields` selection so the nested contract getters can be
/// folded back into `ProcessInfo`'s `*_report` fields (serde names
/// match the schema's camelCase getters, so `rename_all =
/// "camelCase"` carries the mapping).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProcessWire {
    /// `id`.
    pub id: ProcessId,
    /// `pid`.
    pub pid: u32,
    /// `programName`.
    pub program_name: String,
    /// `label`.
    pub label: Label,
    /// `terminateOnExit`.
    pub terminate_on_exit: bool,
    /// `state`.
    pub state: ProcessState,
    /// `spawnSequence`.
    pub spawn_sequence: SpawnSequence,
    /// `spawnedAt`.
    #[serde(default)]
    pub spawned_at: Option<SpawnedAt>,
    /// `restartCount`.
    #[serde(default)]
    pub restart_count: u32,
    /// `config`.
    pub config: ProcessConfig,
    /// `capabilities`.
    #[serde(default)]
    pub capabilities: Vec<SmearorInterface>,
    /// `external`.
    #[serde(default)]
    pub external: bool,
    /// `busName`.
    #[serde(default)]
    pub bus_name: Option<BusName>,
    /// `contracts` - the nested contract views carrying the
    /// live-report getters.
    #[serde(default)]
    pub contracts: ContractsWire,
    /// `instances` - the named contract instances' live sets.
    #[serde(default)]
    pub instances: Vec<ContractInstanceWire>,
}

impl From<ProcessWire> for ProcessInfo {
    /// Folds the nested `contracts.*` `Supported*`/`IsLayer`/
    /// `Namespace`/region getters back into the report mirrors;
    /// `null` getters decode to the report's empty defaults ("no
    /// report yet" stays invisible-free, matching the empty-list
    /// semantics).
    fn from(wire: ProcessWire) -> Self {
        Self {
            id: wire.id,
            pid: wire.pid,
            program_name: wire.program_name,
            label: wire.label,
            terminate_on_exit: wire.terminate_on_exit,
            config: Arc::new(wire.config),
            rotation: None,
            rotation_report: wire.contracts.rotation.into(),
            presentation_report: wire.contracts.presentation.into(),
            style_report: wire.contracts.style.into(),
            surface_report: wire.contracts.surface.into(),
            state: wire.state,
            spawn_sequence: wire.spawn_sequence,
            spawned_at: wire.spawned_at,
            restart_count: wire.restart_count,
            capabilities: wire.capabilities,
            external: wire.external,
            bus_name: wire.bus_name,
            instances: wire.instances.into_iter().map(Into::into).collect(),
        }
    }
}
