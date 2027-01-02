//! `report_rotation` - the `io.smearor.Rotation1` batch report:
//! `process(id) { reportRotation(properties) }`, the typed
//! counterpart of the D-Bus `a{sv}` map.

use cynic::InputObject;
use cynic::QueryFragment;
use cynic::QueryVariables;
use process_manager_model::InstanceId;
use process_manager_model::ProcessId;
use serde::Deserialize;
use smearor_commons_geometry::Rotation;
use smearor_rotation_model::RotationProperty;

use crate::ClientError;
use crate::ProcessManagerClient;
use crate::contract_args::AnimationKindArgument;
use crate::contract_args::FillStrategyArgument;
use crate::contract_args::RotationArgument;
use crate::contract_args::RotationModeArgument;

/// The `RotationReportInput` fields - `None` fields are omitted from
/// the document, so a report only carries the properties a process
/// actually declares.
#[derive(Debug, Default, Clone, InputObject)]
#[cynic(
    graphql_type = "RotationReportInput",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema"
)]
pub struct RotationReportInput {
    /// `Rotation` - the view orientation in degrees.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub rotation: Option<RotationArgument>,
    /// `Fill` - grow the child to fill the rotated allocation.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub fill: Option<bool>,
    /// `FillStrategy` - how the child scales into the allocation.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub fill_strategy: Option<FillStrategyArgument>,
    /// `NaturalChildSize` - measure the child at its natural size.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub natural_child_size: Option<bool>,
    /// `MeasureRotatedBounds` - report rotated bounds to the layout.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub measure_rotated_bounds: Option<bool>,
    /// `GestureRotation` - touch rotation gestures enabled.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub gesture_rotation: Option<bool>,
    /// `Animations` - animate rotation transitions.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub animations: Option<bool>,
    /// `AnimationSpeedMs` - transition duration in milliseconds.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub animation_speed_ms: Option<i32>,
    /// `AnimationOvershoot` - overshoot factor of the rotation spring.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub animation_overshoot: Option<f64>,
    /// `AnimationZoom` - zoom-out scale during animated rotations.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub animation_zoom: Option<f64>,
    /// `AnimationKind` - which transition animation runs.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub animation_kind: Option<AnimationKindArgument>,
    /// `InputRegion` - rotate the input region along with the view.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub input_region: Option<bool>,
    /// `SupportedProperties` - the contract properties the backend
    /// declares (read-only).
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub supported_properties: Option<Vec<String>>,
    /// `RotationMode` - the rotation vocabulary the backend honors
    /// (read-only).
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub rotation_mode: Option<RotationModeArgument>,
    /// `AllowedRotations` - the positions a `steps`-mode backend
    /// honors, in degrees like `rotation` (read-only).
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub allowed_rotations: Option<Vec<f64>>,
    /// `PreferredRotations` - the soft snap targets a `free`-mode
    /// backend suggests, in degrees like `rotation` (read-only).
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub preferred_rotations: Option<Vec<f64>>,
}

impl FromIterator<RotationProperty> for RotationReportInput {
    /// Builds the input object from reported contract properties -
    /// the typed mirror of the D-Bus `a{sv}` map (later entries win on
    /// duplicates).
    fn from_iter<T: IntoIterator<Item = RotationProperty>>(iter: T) -> Self {
        let mut input = Self::default();
        for property in iter {
            match property {
                RotationProperty::Rotation(degrees) => input.rotation = Some(Rotation::from_degrees(degrees).into()),
                RotationProperty::Fill(fill) => input.fill = Some(fill),
                RotationProperty::FillStrategy(strategy) => input.fill_strategy = Some(strategy.into()),
                RotationProperty::NaturalChildSize(enabled) => input.natural_child_size = Some(enabled),
                RotationProperty::MeasureRotatedBounds(enabled) => input.measure_rotated_bounds = Some(enabled),
                RotationProperty::GestureRotation(enabled) => input.gesture_rotation = Some(enabled),
                RotationProperty::Animations(enabled) => input.animations = Some(enabled),
                RotationProperty::AnimationSpeedMs(speed_ms) => input.animation_speed_ms = Some(i32::try_from(speed_ms.as_u64()).unwrap_or(i32::MAX)),
                RotationProperty::AnimationOvershoot(overshoot) => input.animation_overshoot = Some(overshoot.as_f64()),
                RotationProperty::AnimationZoom(zoom) => input.animation_zoom = Some(zoom.as_f64()),
                RotationProperty::AnimationKind(kind) => input.animation_kind = Some(kind.into()),
                RotationProperty::InputRegion(enabled) => input.input_region = Some(enabled),
                RotationProperty::SupportedProperties(names) => input.supported_properties = Some(names.into_vec()),
                RotationProperty::RotationMode(mode) => input.rotation_mode = Some(mode.into()),
                RotationProperty::AllowedRotations(angles) => input.allowed_rotations = Some(angles.to_degrees_vec()),
                RotationProperty::PreferredRotations(angles) => input.preferred_rotations = Some(angles.to_degrees_vec()),
            }
        }
        input
    }
}

/// Variables for `process(id) { reportRotation(properties) }`.
#[derive(Debug, Clone, QueryVariables)]
#[cynic(schema_module = "process_manager_model::schema", rename_all = "camelCase")]
pub(crate) struct ReportVariables {
    /// The reported properties.
    pub properties: RotationReportInput,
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
    /// `reportRotation` result.
    #[arguments(instance: $instance, properties: $properties)]
    report_rotation: bool,
}

/// Root-field wrapper for `process(id) { reportRotation }`.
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
    /// `reportRotation` result.
    pub report_rotation: bool,
}

impl ProcessManagerClient {
    /// Reports `properties` as process `id`'s actual
    /// `io.smearor.Rotation1` state (`process(id) { reportRotation }`)
    /// - e.g. a wrapper after a user rotation gesture.
    pub async fn report_rotation(&self, id: ProcessId, instance: Option<InstanceId>, properties: impl Into<RotationReportInput>) -> Result<bool, ClientError> {
        let properties = properties.into();
        let reply: ReportReply = self
            .call_mutation::<ReportMutation, _, _>("process", ReportVariables { id, instance, properties })
            .await?;
        Ok(reply.report_rotation)
    }
}
