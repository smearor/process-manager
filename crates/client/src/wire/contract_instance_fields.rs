//! `ContractInstanceFields` - selection fragment for one entry of
//! `Process.instances` (`ContractInstanceView`).

use crate::wire::ContractsFields;
use cynic::QueryFragment;
use process_manager_model::SmearorInterface;

/// Selection fragment for the `ContractInstanceView` object type -
/// the live contract set of one named instance (`contracts` is the
/// same view `Process.contracts` exposes). The live `rotation`
/// mirror is deliberately not selected - the desired side arrives
/// via `config.instances`, matching the canonical `rotation: None`
/// fold.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "ContractInstanceView",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema"
)]
pub(crate) struct ContractInstanceFields {
    /// `id` field (`String` on the wire - the decode target parses
    /// it into `InstanceId`).
    pub id: String,
    /// `capabilities` field - the instance's own served interfaces.
    pub capabilities: Vec<SmearorInterface>,
    /// `contracts` field - the nested contract views folded back
    /// into `ContractInstance`'s `*_report` mirrors on decode.
    pub contracts: ContractsFields,
}
