//! `report_surface` - the `io.smearor.Surface1` batch report:
//! `process(id) { reportSurface(properties) }`.

use cynic::InputObject;
use cynic::QueryFragment;
use cynic::QueryVariables;
use process_manager_model::InstanceId;
use process_manager_model::ProcessId;
use serde::Deserialize;
use smearor_translucency_model::SurfaceProperty;

use crate::ClientError;
use crate::ProcessManagerClient;
use crate::contract_args::AnimationEasingArgument;

/// The `SurfaceReportInput` fields - `None` fields are omitted from
/// the document.
#[derive(Debug, Default, Clone, InputObject)]
#[cynic(
    graphql_type = "SurfaceReportInput",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema"
)]
pub struct SurfaceReportInput {
    /// `BackgroundOpacity` - opacity of the surface backdrop.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub background_opacity: Option<f64>,
    /// `BackgroundColor` - CSS color of the surface backdrop.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub background_color: Option<String>,
    /// `ClickThrough` - pass input through the surface.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub click_through: Option<bool>,
    /// `Hidden` - the surface stays unmapped while the process runs.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    /// `ClickThroughRegion` (read) - the surface-coordinate
    /// rectangles still taking input while `ClickThrough` is on, in
    /// the contract wire form `"x,y,w,h;x,y,w,h"`.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub click_through_region: Option<String>,
    /// `ChildBackgroundOpacity` - opacity of the child backdrop.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub child_background_opacity: Option<f64>,
    /// `ChildBackgroundColor` - CSS color of the child backdrop.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub child_background_color: Option<String>,
    /// `Animations` - animate opacity transitions.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub animations: Option<bool>,
    /// `AnimationSpeedMs` - transition duration in milliseconds.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub animation_speed_ms: Option<i32>,
    /// `AnimationEasing` - the transition timing curve.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub animation_easing: Option<AnimationEasingArgument>,
    /// `SupportedProperties` - the contract properties the backend
    /// declares (read-only).
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub supported_properties: Option<Vec<String>>,
}

impl FromIterator<SurfaceProperty> for SurfaceReportInput {
    /// Builds the input object from reported contract properties.
    fn from_iter<T: IntoIterator<Item = SurfaceProperty>>(iter: T) -> Self {
        let mut input = Self::default();
        for property in iter {
            match property {
                SurfaceProperty::BackgroundOpacity(opacity) => input.background_opacity = Some(opacity.as_f64()),
                SurfaceProperty::BackgroundColor(color) => input.background_color = Some(color.as_ref().map(|color| color.to_string()).unwrap_or_default()),
                SurfaceProperty::ClickThrough(enabled) => input.click_through = Some(enabled),
                SurfaceProperty::Hidden(hidden) => input.hidden = Some(hidden),
                SurfaceProperty::ClickThroughRegion(region) => input.click_through_region = Some(region.to_string()),
                SurfaceProperty::ChildBackgroundOpacity(opacity) => input.child_background_opacity = Some(opacity.as_f64()),
                SurfaceProperty::ChildBackgroundColor(color) => {
                    input.child_background_color = Some(color.as_ref().map(|color| color.to_string()).unwrap_or_default())
                }
                SurfaceProperty::Animations(enabled) => input.animations = Some(enabled),
                SurfaceProperty::AnimationSpeedMs(speed_ms) => input.animation_speed_ms = Some(i32::try_from(speed_ms.as_u64()).unwrap_or(i32::MAX)),
                SurfaceProperty::AnimationEasing(easing) => input.animation_easing = Some(easing.into()),
                SurfaceProperty::SupportedProperties(names) => input.supported_properties = Some(names.into_vec()),
            }
        }
        input
    }
}

/// Variables for `process(id) { reportSurface(properties) }`.
#[derive(Debug, Clone, QueryVariables)]
#[cynic(schema_module = "process_manager_model::schema", rename_all = "camelCase")]
pub(crate) struct ReportVariables {
    /// The reported properties.
    pub properties: SurfaceReportInput,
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
    /// `reportSurface` result.
    #[arguments(instance: $instance, properties: $properties)]
    report_surface: bool,
}

/// Root-field wrapper for `process(id) { reportSurface }`.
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
    /// `reportSurface` result.
    pub report_surface: bool,
}

impl ProcessManagerClient {
    /// Reports `properties` as process `id`'s actual
    /// `io.smearor.Surface1` state (`process(id) { reportSurface }`)
    /// - e.g. a measured background opacity.
    pub async fn report_surface(&self, id: ProcessId, instance: Option<InstanceId>, properties: impl Into<SurfaceReportInput>) -> Result<bool, ClientError> {
        let properties = properties.into();
        let reply: ReportReply = self
            .call_mutation::<ReportMutation, _, _>("process", ReportVariables { id, instance, properties })
            .await?;
        Ok(reply.report_surface)
    }
}
