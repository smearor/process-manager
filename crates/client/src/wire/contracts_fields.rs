//! `ContractsFields` - selection fragment for the `ContractsView`
//! object type, one sub-view per `io.smearor.*` contract.

use crate::wire::PresentationContractFields;
use crate::wire::RotationContractFields;
use crate::wire::StyleContractFields;
use crate::wire::SurfaceContractFields;
use cynic::QueryFragment;

/// Selection fragment for the `ContractsView` object type - one
/// sub-view per `io.smearor.*` contract.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "ContractsView",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema"
)]
pub(crate) struct ContractsFields {
    /// `rotation` field (`Rotation1`).
    pub rotation: RotationContractFields,
    /// `style` field (`Style1`).
    pub style: StyleContractFields,
    /// `surface` field (`Surface1`).
    pub surface: SurfaceContractFields,
    /// `presentation` field (`Presentation1`).
    pub presentation: PresentationContractFields,
}
