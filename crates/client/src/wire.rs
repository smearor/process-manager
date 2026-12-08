//! Selection fragments and decode targets for the wire shapes.
//!
//! The `QueryFragment` structs are selection markers only - cynic
//! derives the document from them and checks every field against
//! `schema.graphql` at compile time; the response decodes through the
//! model types' `Deserialize` (their serde names match the schema's
//! camelCase fields). `pid` is `i32` in the fragments because GraphQL
//! `Int` is signed - the model's `u32` decodes the same JSON number.

use cynic::QueryFragment;
use process_manager_model::EventKind;
use process_manager_model::ExitCode;
use process_manager_model::ExitSignal;
use process_manager_model::Label;
use process_manager_model::ProcessConfig;
use process_manager_model::ProcessEventData;
use process_manager_model::ProcessId;
use process_manager_model::ProcessState;
use process_manager_model::Signal;
use process_manager_model::SpawnSequence;
use process_manager_model::SpawnedAt;
use serde::Deserialize;

use crate::ClientError;
use crate::ProcessEvent;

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
                .map(|data| Self::Domain { kind, data })
                .ok_or_else(|| ClientError::Protocol(format!("{kind:?} event without data payload"))),
        }
    }
}
