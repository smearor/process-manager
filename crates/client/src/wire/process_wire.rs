//! `ProcessWire` - decode target for one `process`/`processes`
//! payload, folded back into [`ProcessInfo`] by `From`.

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
use smearor_commons_geometry::RotationRad;
use smearor_presentation_model::PresentationReport;
use smearor_rotation_model::RotationReport;
use smearor_theme_model::NamedColor;
use smearor_theme_model::StyleReport;
use smearor_translucency_model::SurfaceReport;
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
            rotation_report: RotationReport {
                supported_properties: wire.contracts.rotation.supported_properties.unwrap_or_default(),
                rotation_mode: wire.contracts.rotation.rotation_mode,
                allowed_rotations: wire
                    .contracts
                    .rotation
                    .allowed_rotations
                    .map(|degrees| degrees.into_iter().map(RotationRad::from_degrees).collect())
                    .unwrap_or_default(),
                preferred_rotations: wire
                    .contracts
                    .rotation
                    .preferred_rotations
                    .map(|degrees| degrees.into_iter().map(RotationRad::from_degrees).collect())
                    .unwrap_or_default(),
            },
            presentation_report: PresentationReport {
                is_layer: wire.contracts.presentation.is_layer,
                namespace: wire.contracts.presentation.namespace,
                supported_properties: wire.contracts.presentation.supported_properties.unwrap_or_default(),
                supported_modes: wire.contracts.presentation.supported_modes.unwrap_or_default(),
                supported_layers: wire.contracts.presentation.supported_layers.unwrap_or_default(),
            },
            style_report: StyleReport {
                known_color_names: wire
                    .contracts
                    .style
                    .known_color_names
                    .unwrap_or_default()
                    .into_iter()
                    .map(NamedColor::from)
                    .collect(),
                supported_properties: wire.contracts.style.supported_properties.unwrap_or_default(),
            },
            surface_report: SurfaceReport {
                click_through_region: wire.contracts.surface.click_through_region,
                supported_properties: wire.contracts.surface.supported_properties.unwrap_or_default(),
            },
            state: wire.state,
            spawn_sequence: wire.spawn_sequence,
            spawned_at: wire.spawned_at,
            restart_count: wire.restart_count,
            capabilities: wire.capabilities,
            external: wire.external,
            bus_name: wire.bus_name,
            instances: Vec::new(),
        }
    }
}
