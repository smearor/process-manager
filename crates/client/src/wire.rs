//! Selection fragments and decode targets for the wire shapes.
//!
//! The `QueryFragment` structs are selection markers only - cynic
//! derives the document from them and checks every field against
//! `schema.graphql` at compile time; the response decodes through the
//! model types' `Deserialize` (their serde names match the schema's
//! camelCase fields). `pid` is `i32` in the fragments because GraphQL
//! `Int` is signed - the model's `u32` decodes the same JSON number.

use cynic::QueryFragment;
use process_manager_model::BusName;
use process_manager_model::EventKind;
use process_manager_model::ExitCode;
use process_manager_model::ExitSignal;
use process_manager_model::Label;
use process_manager_model::ProcessConfig;
use process_manager_model::ProcessEventData;
use process_manager_model::ProcessId;
use process_manager_model::ProcessInfo;
use process_manager_model::ProcessMetrics;
use process_manager_model::ProcessState;
use process_manager_model::Signal;
use process_manager_model::SmearorInterface;
use process_manager_model::SpawnSequence;
use process_manager_model::SpawnedAt;
use serde::Deserialize;
use smearor_commons_geometry::RotationRad;
use smearor_commons_layer::DisplayMode;
use smearor_commons_layer::SmearorLayer;
use smearor_presentation_model::PresentationReport;
use smearor_rotation_model::RotationMode;
use smearor_rotation_model::RotationReport;
use smearor_theme_model::NamedColor;
use smearor_theme_model::StyleReport;
use smearor_translucency_model::SurfaceRegion;
use smearor_translucency_model::SurfaceReport;

use crate::ClientError;
use crate::ProcessEvent;
use crate::contract_args::DisplayModeArgument;
use crate::contract_args::RotationModeArgument;
use crate::contract_args::SmearorLayerArgument;

use std::sync::Arc;

/// Selection fragment for the `Process` object type - shared by the
/// `processes` and `process` queries.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "Process",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema"
)]
pub(crate) struct ProcessFields {
    /// `id` field.
    pub id: ProcessId,
    /// `pid` field (`Int` is `i32` on the wire).
    pub pid: i32,
    /// `programName` field.
    pub program_name: String,
    /// `label` field.
    pub label: Label,
    /// `terminateOnExit` field.
    pub terminate_on_exit: bool,
    /// `state` field.
    pub state: ProcessState,
    /// `spawnSequence` field.
    pub spawn_sequence: SpawnSequence,
    /// `spawnedAt` field (`null` while waiting on dependencies).
    pub spawned_at: Option<SpawnedAt>,
    /// `restartCount` field (`Int` is `i32` on the wire).
    pub restart_count: i32,
    /// `config` field (`JSON` scalar mapped to `ProcessConfig`).
    pub config: ProcessConfig,
    /// `capabilities` field - the served `io.smearor.*` interfaces;
    /// the sidebar gates its contract groups on it.
    pub capabilities: Vec<SmearorInterface>,
    /// `external` field - `true` for a D-Bus-adopted process not
    /// spawned by the manager.
    pub external: bool,
    /// `busName` field - the well-known name an external was
    /// discovered under (`null` for managed processes).
    pub bus_name: Option<BusName>,
    /// `rotationSupportedProperties` field - folded into
    /// `ProcessInfo::rotation_report` on decode.
    pub rotation_supported_properties: Option<Vec<String>>,
    /// `rotationMode` field - folded into `rotation_report`.
    pub rotation_mode: Option<RotationModeArgument>,
    /// `allowedRotations` field - folded into `rotation_report`.
    pub allowed_rotations: Option<Vec<f64>>,
    /// `preferredRotations` field - folded into `rotation_report`.
    pub preferred_rotations: Option<Vec<f64>>,
    /// `styleKnownColorNames` field - folded into
    /// `ProcessInfo::style_report`.
    pub style_known_color_names: Option<Vec<String>>,
    /// `styleSupportedProperties` field - folded into
    /// `ProcessInfo::style_report`.
    pub style_supported_properties: Option<Vec<String>>,
    /// `surfaceSupportedProperties` field - folded into
    /// `ProcessInfo::surface_report`.
    pub surface_supported_properties: Option<Vec<String>>,
    /// `surfaceClickThroughRegion` field - folded into
    /// `ProcessInfo::surface_report`.
    pub surface_click_through_region: Option<Vec<RectIntFields>>,
    /// `presentationIsLayer` field - folded into
    /// `ProcessInfo::presentation_report`.
    pub presentation_is_layer: Option<bool>,
    /// `presentationNamespace` field - folded into
    /// `ProcessInfo::presentation_report`.
    pub presentation_namespace: Option<String>,
    /// `presentationSupportedProperties` field - folded into
    /// `ProcessInfo::presentation_report`.
    pub presentation_supported_properties: Option<Vec<String>>,
    /// `presentationSupportedModes` field - folded into
    /// `ProcessInfo::presentation_report`.
    pub presentation_supported_modes: Option<Vec<DisplayModeArgument>>,
    /// `presentationSupportedLayers` field - folded into
    /// `ProcessInfo::presentation_report`.
    pub presentation_supported_layers: Option<Vec<SmearorLayerArgument>>,
}

/// Selection fragment for the `RectInt` object type - the
/// `SurfaceRegion` rectangles decode through serde, this only
/// carries the selection.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "RectInt",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema"
)]
pub(crate) struct RectIntFields {
    /// `min` field.
    pub min: Vec2IntFields,
    /// `size` field.
    pub size: Vec2IntFields,
}

/// Selection fragment for the `Vec2Int` object type.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "Vec2Int",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema"
)]
pub(crate) struct Vec2IntFields {
    /// `x` field.
    pub x: i32,
    /// `y` field.
    pub y: i32,
}

/// Decode target for one `process`/`processes` payload - mirrors the
/// `ProcessFields` selection so the flat report getters can be folded
/// back into `ProcessInfo`'s `*_report` fields (serde names match the
/// schema's camelCase getters, so `rename_all = "camelCase"` carries
/// the mapping).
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
    /// `rotationSupportedProperties` (`null` while unreported).
    #[serde(default)]
    pub rotation_supported_properties: Option<Vec<String>>,
    /// `rotationMode` (`null` while unreported).
    #[serde(default)]
    pub rotation_mode: Option<RotationMode>,
    /// `allowedRotations` (`null` while unreported).
    #[serde(default)]
    pub allowed_rotations: Option<Vec<f64>>,
    /// `preferredRotations` (`null` while unreported).
    #[serde(default)]
    pub preferred_rotations: Option<Vec<f64>>,
    /// `styleKnownColorNames` (`null` while unreported).
    #[serde(default)]
    pub style_known_color_names: Option<Vec<String>>,
    /// `styleSupportedProperties` (`null` while unreported).
    #[serde(default)]
    pub style_supported_properties: Option<Vec<String>>,
    /// `surfaceSupportedProperties` (`null` while unreported).
    #[serde(default)]
    pub surface_supported_properties: Option<Vec<String>>,
    /// `surfaceClickThroughRegion` (`null` while unreported).
    #[serde(default)]
    pub surface_click_through_region: Option<SurfaceRegion>,
    /// `presentationIsLayer` (`null` while unreported).
    #[serde(default)]
    pub presentation_is_layer: Option<bool>,
    /// `presentationNamespace` (`null` while unreported).
    #[serde(default)]
    pub presentation_namespace: Option<String>,
    /// `presentationSupportedProperties` (`null` while unreported).
    #[serde(default)]
    pub presentation_supported_properties: Option<Vec<String>>,
    /// `presentationSupportedModes` (`null` while unreported).
    #[serde(default)]
    pub presentation_supported_modes: Option<Vec<DisplayMode>>,
    /// `presentationSupportedLayers` (`null` while unreported).
    #[serde(default)]
    pub presentation_supported_layers: Option<Vec<SmearorLayer>>,
}

impl From<ProcessWire> for ProcessInfo {
    /// Folds the flat `*Supported*`/`IsLayer`/`Namespace`/region
    /// getters back into the report mirrors; `null` getters decode to
    /// the report's empty defaults ("no report yet" stays invisible-
    /// free, matching the empty-list semantics).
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
                supported_properties: wire.rotation_supported_properties.unwrap_or_default(),
                rotation_mode: wire.rotation_mode,
                allowed_rotations: wire
                    .allowed_rotations
                    .map(|degrees| degrees.into_iter().map(RotationRad::from_degrees).collect())
                    .unwrap_or_default(),
                preferred_rotations: wire
                    .preferred_rotations
                    .map(|degrees| degrees.into_iter().map(RotationRad::from_degrees).collect())
                    .unwrap_or_default(),
            },
            presentation_report: PresentationReport {
                is_layer: wire.presentation_is_layer,
                namespace: wire.presentation_namespace,
                supported_properties: wire.presentation_supported_properties.unwrap_or_default(),
                supported_modes: wire.presentation_supported_modes.unwrap_or_default(),
                supported_layers: wire.presentation_supported_layers.unwrap_or_default(),
            },
            style_report: StyleReport {
                known_color_names: wire.style_known_color_names.unwrap_or_default().into_iter().map(NamedColor::from).collect(),
                supported_properties: wire.style_supported_properties.unwrap_or_default(),
            },
            surface_report: SurfaceReport {
                click_through_region: wire.surface_click_through_region,
                supported_properties: wire.surface_supported_properties.unwrap_or_default(),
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

/// Selection fragment for the `ProcessEventData` object type.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "ProcessEventData",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema"
)]
pub(crate) struct ProcessEventDataFields {
    /// `id` field.
    pub id: ProcessId,
    /// `pid` field (`Int` is `i32` on the wire).
    pub pid: i32,
    /// `label` field.
    pub label: Label,
    /// `programName` field.
    pub program_name: String,
    /// `state` field.
    pub state: ProcessState,
    /// `exitCode` field.
    pub exit_code: Option<ExitCode>,
    /// `exitSignal` field.
    pub exit_signal: Option<ExitSignal>,
    /// `signal` field.
    pub signal: Option<Signal>,
}

/// Selection fragment for the `DesktopApplication` object type.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "DesktopApplication",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema"
)]
pub(crate) struct DesktopApplicationFields {
    /// `name` field.
    pub name: String,
    /// `command` field.
    pub command: String,
    /// `args` field.
    pub args: Vec<String>,
    /// `icon` field.
    pub icon: Option<String>,
}

/// Selection fragment for the `ProcessEvent` object type.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "ProcessEvent",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema"
)]
pub(crate) struct ProcessEventFields {
    /// `kind` field.
    pub kind: EventKind,
    /// `skipped` field (`LAGGED` only).
    pub skipped: Option<i32>,
    /// `data` field (`null` on `LAGGED`).
    pub data: Option<ProcessEventDataFields>,
    /// `metrics` field (`METRICS` only).
    pub metrics: Option<ProcessMetricsFields>,
}

/// Selection fragment for the `ProcessMetrics` object type.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "ProcessMetrics",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema"
)]
pub(crate) struct ProcessMetricsFields {
    /// `cpuPercent` field.
    pub cpu_percent: Option<f64>,
    /// `pssBytes` field (`Int` is `i32` on the wire).
    pub pss_bytes: Option<i32>,
}

/// Decode target for a `data.processEvents` payload - the public
/// [`ProcessEvent`] shapes the same information without
/// `Option`-padding.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProcessEventWire {
    /// The event kind.
    pub kind: EventKind,
    /// Dropped-event count (`LAGGED` only).
    pub skipped: Option<i64>,
    /// The process context (`null` on `LAGGED`).
    pub data: Option<ProcessEventData>,
    /// The utilization sample (`METRICS` only).
    pub metrics: Option<ProcessMetrics>,
}

impl TryFrom<ProcessEventWire> for ProcessEvent {
    type Error = ClientError;

    fn try_from(wire: ProcessEventWire) -> Result<Self, ClientError> {
        match wire.kind {
            EventKind::Lagged => Ok(Self::Lagged {
                skipped: wire.skipped.unwrap_or(0).max(0) as u64,
            }),
            kind => wire
                .data
                .map(|data| Self::Domain {
                    kind,
                    data,
                    metrics: wire.metrics,
                })
                .ok_or_else(|| ClientError::Protocol(format!("{kind:?} event without data payload"))),
        }
    }
}
