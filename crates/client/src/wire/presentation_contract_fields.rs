//! `PresentationContractFields` - selection fragment for the
//! `PresentationContractView` object type (the `Presentation1`
//! live-report getters).

use crate::contract_args::DisplayModeArgument;
use crate::contract_args::SmearorLayerArgument;
use cynic::QueryFragment;

/// Selection fragment for the `PresentationContractView` object
/// type - the `Presentation1` live-report getters.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "PresentationContractView",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema"
)]
pub(crate) struct PresentationContractFields {
    /// `isLayer` field - folded into `ProcessInfo::presentation_report`.
    pub is_layer: Option<bool>,
    /// `namespace` field - folded into `presentation_report`.
    pub namespace: Option<String>,
    /// `supportedProperties` field - folded into `presentation_report`.
    pub supported_properties: Option<Vec<String>>,
    /// `supportedModes` field - folded into `presentation_report`.
    pub supported_modes: Option<Vec<DisplayModeArgument>>,
    /// `supportedLayers` field - folded into `presentation_report`.
    pub supported_layers: Option<Vec<SmearorLayerArgument>>,
}
