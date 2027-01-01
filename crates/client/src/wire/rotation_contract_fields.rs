//! `RotationContractFields` - selection fragment for the
//! `RotationContractView` object type (the `Rotation1` live-report
//! getters).

use crate::contract_args::RotationModeArgument;
use cynic::QueryFragment;

/// Selection fragment for the `RotationContractView` object type -
/// the `Rotation1` live-report getters.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "RotationContractView",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema"
)]
pub(crate) struct RotationContractFields {
    /// `supportedProperties` field - folded into
    /// `ProcessInfo::rotation_report` on decode.
    pub supported_properties: Option<Vec<String>>,
    /// `rotationMode` field - folded into `rotation_report`.
    pub rotation_mode: Option<RotationModeArgument>,
    /// `allowedRotations` field - folded into `rotation_report`.
    pub allowed_rotations: Option<Vec<f64>>,
    /// `preferredRotations` field - folded into `rotation_report`.
    pub preferred_rotations: Option<Vec<f64>>,
}
