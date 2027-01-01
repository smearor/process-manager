//! `ProcessEventDataFields` - selection fragment for the
//! `ProcessEventData` object type.

use cynic::QueryFragment;
use process_manager_model::ExitCode;
use process_manager_model::ExitSignal;
use process_manager_model::Label;
use process_manager_model::ProcessId;
use process_manager_model::ProcessState;
use process_manager_model::Signal;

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
