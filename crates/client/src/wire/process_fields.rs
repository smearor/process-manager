//! `ProcessFields` - selection fragment for the `Process` object
//! type, shared by the `processes` and `process` queries.

use crate::wire::ContractInstanceFields;
use crate::wire::ContractsFields;
use cynic::QueryFragment;
use process_manager_model::BusName;
use process_manager_model::Label;
use process_manager_model::ProcessConfig;
use process_manager_model::ProcessId;
use process_manager_model::ProcessState;
use process_manager_model::SmearorInterface;
use process_manager_model::SpawnSequence;
use process_manager_model::SpawnedAt;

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
    /// `contracts` field - the nested contract views; their live
    /// report fields fold back into `ProcessInfo`'s `*_report`
    /// mirrors on decode.
    pub contracts: ContractsFields,
    /// `instances` field - the named contract instances, folded into
    /// `ProcessInfo.instances` on decode.
    pub instances: Vec<ContractInstanceFields>,
}
