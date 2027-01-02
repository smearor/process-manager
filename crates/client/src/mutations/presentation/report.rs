//! `report_presentation` - the `io.smearor.Presentation1` batch report:
//! `process(id) { reportPresentation(properties) }`, the typed
//! counterpart of the D-Bus `a{sv}` map.

use cynic::InputObject;
use cynic::QueryFragment;
use cynic::QueryVariables;
use process_manager_model::InstanceId;
use process_manager_model::ProcessId;
use serde::Deserialize;
use smearor_presentation_model::PresentationProperty;

use crate::ClientError;
use crate::ProcessManagerClient;
use crate::contract_args::AnchorsArgument;
use crate::contract_args::DisplayModeArgument;
use crate::contract_args::KeyboardInteractivityArgument;
use crate::contract_args::MarginsArgument;
use crate::contract_args::SmearorLayerArgument;

/// The `PresentationReportInput` fields - `None` fields are omitted
/// from the document, so a report only carries the properties a
/// process actually declares.
#[derive(Debug, Default, Clone, InputObject)]
#[cynic(
    graphql_type = "PresentationReportInput",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema"
)]
pub struct PresentationReportInput {
    /// `Mode` - `windowed`, `fullscreen` or `layer`.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub mode: Option<DisplayModeArgument>,
    /// `Layer` - `background`, `bottom`, `top` or `overlay`.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub layer: Option<SmearorLayerArgument>,
    /// `ExclusiveZone` - pixels reserved along the surface edges.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub exclusive_zone: Option<i32>,
    /// `IsLayer` - the live surface is a layer surface.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub is_layer: Option<bool>,
    /// `Namespace` - the layer-shell namespace.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,
    /// `Anchors` - the edges the layer surface docks to.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub anchors: Option<AnchorsArgument>,
    /// `Margins` - per-edge pixel offsets.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub margins: Option<MarginsArgument>,
    /// `KeyboardInteractivity` - the layer-shell keyboard mode.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub keyboard_interactivity: Option<KeyboardInteractivityArgument>,
    /// `OnAllWorkspaces` - the all-workspaces pick.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub on_all_workspaces: Option<bool>,
    /// `SupportedProperties` - the contract properties the backend
    /// declares (read-only).
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub supported_properties: Option<Vec<String>>,
    /// `SupportedModes` - the `Mode` values the backend accepts
    /// (read-only).
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub supported_modes: Option<Vec<DisplayModeArgument>>,
    /// `SupportedLayers` - the `Layer` values the backend accepts
    /// (read-only).
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub supported_layers: Option<Vec<SmearorLayerArgument>>,
}

impl FromIterator<PresentationProperty> for PresentationReportInput {
    /// Builds the input object from reported contract properties.
    fn from_iter<T: IntoIterator<Item = PresentationProperty>>(iter: T) -> Self {
        let mut input = Self::default();
        for property in iter {
            match property {
                PresentationProperty::Mode(mode) => input.mode = Some(mode.into()),
                PresentationProperty::Layer(layer) => input.layer = Some(layer.into()),
                PresentationProperty::ExclusiveZone(zone) => input.exclusive_zone = Some(zone.as_i32()),
                PresentationProperty::IsLayer(is_layer) => input.is_layer = Some(is_layer),
                PresentationProperty::Namespace(namespace) => input.namespace = Some(namespace),
                PresentationProperty::Anchors(anchors) => input.anchors = Some(anchors.into()),
                PresentationProperty::Margins(margins) => input.margins = Some(margins.into()),
                PresentationProperty::KeyboardInteractivity(mode) => input.keyboard_interactivity = Some(mode.into()),
                PresentationProperty::OnAllWorkspaces(flag) => input.on_all_workspaces = Some(flag),
                PresentationProperty::SupportedProperties(names) => input.supported_properties = Some(names.into_vec()),
                PresentationProperty::SupportedModes(modes) => input.supported_modes = Some(modes.into_vec().into_iter().map(Into::into).collect()),
                PresentationProperty::SupportedLayers(layers) => input.supported_layers = Some(layers.into_vec().into_iter().map(Into::into).collect()),
            }
        }
        input
    }
}

/// Variables for `process(id) { reportPresentation(properties) }`.
#[derive(Debug, Clone, QueryVariables)]
#[cynic(schema_module = "process_manager_model::schema", rename_all = "camelCase")]
pub(crate) struct ReportVariables {
    /// The reported properties.
    pub properties: PresentationReportInput,
    /// The process id.
    pub id: ProcessId,
    /// The addressed contract instance - `None` selects
    /// the canonical surface.
    pub instance: Option<InstanceId>,
}

/// Selection on `ProcessMutation`.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "ProcessMutation",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema",
    variables = "ReportVariables"
)]
pub(crate) struct ReportFields {
    /// `reportPresentation` result.
    #[arguments(instance: $instance, properties: $properties)]
    report_presentation: bool,
}

/// Root-field wrapper for `process(id) { reportPresentation }`.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "MutationRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema",
    variables = "ReportVariables"
)]
pub(crate) struct ReportMutation {
    /// `process` field.
    #[arguments(id: $id)]
    process: ReportFields,
}

/// Decode target for `data.process`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReportReply {
    /// `reportPresentation` result.
    pub report_presentation: bool,
}

impl ProcessManagerClient {
    /// Reports `properties` as process `id`'s actual
    /// `io.smearor.Presentation1` state
    /// (`process(id) { reportPresentation }`) - e.g. the live surface
    /// kind and namespace after a layer-shell initialization.
    pub async fn report_presentation(
        &self,
        id: ProcessId,
        instance: Option<InstanceId>,
        properties: impl Into<PresentationReportInput>,
    ) -> Result<bool, ClientError> {
        let properties = properties.into();
        let reply: ReportReply = self
            .call_mutation::<ReportMutation, _, _>("process", ReportVariables { id, instance, properties })
            .await?;
        Ok(reply.report_presentation)
    }
}
