//! `report_style` - the `io.smearor.Style1` batch report:
//! `process(id) { reportStyle(properties) }`.

use cynic::InputObject;
use cynic::QueryFragment;
use cynic::QueryVariables;
use process_manager_model::InstanceId;
use process_manager_model::ProcessId;
use serde::Deserialize;
use smearor_theme_model::StyleProperty;

use crate::ClientError;
use crate::ProcessManagerClient;
use crate::contract_args::ColorSchemeArgument;
use crate::contract_args::KnownColorNamesArgument;
use crate::contract_args::NamedColorsArgument;
use crate::contract_args::StyleModeArgument;

/// The `StyleReportInput` fields - `None` fields are omitted from the
/// document.
#[derive(Debug, Default, Clone, InputObject)]
#[cynic(
    graphql_type = "StyleReportInput",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema"
)]
pub struct StyleReportInput {
    /// `ColorScheme` - the color scheme in use.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub color_scheme: Option<ColorSchemeArgument>,
    /// `ThemeName` - the `gtk-theme-name` in use.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub theme_name: Option<String>,
    /// `NamedColors` - `name -> CSS color` overrides in use.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub named_colors: Option<NamedColorsArgument>,
    /// `Stylesheet` - the pushed inline CSS in use.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub stylesheet: Option<String>,
    /// `StyleMode` - the declared rollout participation in use.
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub style_mode: Option<StyleModeArgument>,
    /// `KnownColorNames` - the named-color slots the backend honors
    /// (read-only).
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub known_color_names: Option<KnownColorNamesArgument>,
    /// `SupportedProperties` - the contract properties the backend
    /// declares (read-only).
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub supported_properties: Option<Vec<String>>,
}

impl FromIterator<StyleProperty> for StyleReportInput {
    /// Builds the input object from reported contract properties.
    fn from_iter<T: IntoIterator<Item = StyleProperty>>(iter: T) -> Self {
        let mut input = Self::default();
        for property in iter {
            match property {
                StyleProperty::ColorScheme(scheme) => input.color_scheme = Some(scheme.into()),
                StyleProperty::ThemeName(name) => input.theme_name = Some(name.into_string()),
                StyleProperty::NamedColors(colors) => input.named_colors = Some(colors.into()),
                StyleProperty::Stylesheet(css) => input.stylesheet = Some(css.into_string()),
                StyleProperty::StyleMode(mode) => input.style_mode = Some(mode.into()),
                StyleProperty::KnownColorNames(names) => input.known_color_names = Some(names.into()),
                StyleProperty::SupportedProperties(names) => input.supported_properties = Some(names.into_vec()),
            }
        }
        input
    }
}

/// Variables for `process(id) { reportStyle(properties) }`.
#[derive(Debug, Clone, QueryVariables)]
#[cynic(schema_module = "process_manager_model::schema", rename_all = "camelCase")]
pub(crate) struct ReportVariables {
    /// The reported properties.
    pub properties: StyleReportInput,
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
    /// `reportStyle` result.
    #[arguments(instance: $instance, properties: $properties)]
    report_style: bool,
}

/// Root-field wrapper for `process(id) { reportStyle }`.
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
    /// `reportStyle` result.
    pub report_style: bool,
}

impl ProcessManagerClient {
    /// Reports `properties` as process `id`'s actual
    /// `io.smearor.Style1` state (`process(id) { reportStyle }`) -
    /// e.g. the color scheme in use.
    pub async fn report_style(&self, id: ProcessId, instance: Option<InstanceId>, properties: impl Into<StyleReportInput>) -> Result<bool, ClientError> {
        let properties = properties.into();
        let reply: ReportReply = self
            .call_mutation::<ReportMutation, _, _>("process", ReportVariables { id, instance, properties })
            .await?;
        Ok(reply.report_style)
    }
}
