use async_graphql::InputObject;
use async_graphql::Json;
use smearor_commons_layer::Anchors;
use smearor_commons_layer::DisplayMode;
use smearor_commons_layer::KeyboardInteractivity;
use smearor_commons_layer::Margins;
use smearor_commons_layer::SmearorLayer;
use smearor_presentation_model::ExclusiveZone;
use smearor_presentation_model::PresentationProperty;
use smearor_presentation_model::SupportedLayers;
use smearor_presentation_model::SupportedModes;
use smearor_presentation_model::SupportedProperties;

/// The `io.smearor.Presentation1` properties a process reports as its
/// actual state - the GraphQL spelling of the contract's `a{sv}`
/// property map (`ReportPresentation` on D-Bus). `isLayer`/`namespace`
/// carry the contract's read-only live state.
#[derive(InputObject)]
pub struct PresentationReportInput {
    /// `Mode` - `windowed`, `fullscreen` or `layer`.
    pub mode: Option<DisplayMode>,
    /// `Layer` - `background`, `bottom`, `top` or `overlay`.
    pub layer: Option<SmearorLayer>,
    /// `ExclusiveZone` - pixels reserved along the surface edges; `-2`
    /// asks for the automatic zone.
    pub exclusive_zone: Option<i32>,
    /// `IsLayer` - the live surface is a layer surface.
    pub is_layer: Option<bool>,
    /// `Namespace` - the layer-shell namespace.
    pub namespace: Option<String>,
    /// `Anchors` - the edges the layer surface docks to
    /// (`["top","left"]` wire-name list).
    pub anchors: Option<Json<Anchors>>,
    /// `Margins` - per-edge pixel offsets (`{"top": 12}` map).
    pub margins: Option<Json<Margins>>,
    /// `KeyboardInteractivity` - `none`, `exclusive` or `on-demand`.
    pub keyboard_interactivity: Option<KeyboardInteractivity>,
    /// `OnAllWorkspaces` - the all-workspaces pick.
    pub on_all_workspaces: Option<bool>,
    /// `SupportedProperties` - the contract properties the backend
    /// declares (read-only).
    pub supported_properties: Option<Vec<String>>,
    /// `SupportedModes` - the `Mode` values the backend accepts
    /// (read-only).
    pub supported_modes: Option<Vec<DisplayMode>>,
    /// `SupportedLayers` - the `Layer` values the backend accepts
    /// (read-only).
    pub supported_layers: Option<Vec<SmearorLayer>>,
}

impl PresentationReportInput {
    /// The reported properties in contract order.
    pub fn into_properties(self) -> Vec<PresentationProperty> {
        let mut properties = Vec::new();
        if let Some(mode) = self.mode {
            properties.push(PresentationProperty::Mode(mode));
        }
        if let Some(layer) = self.layer {
            properties.push(PresentationProperty::Layer(layer));
        }
        if let Some(zone) = self.exclusive_zone
            && let Ok(zone) = ExclusiveZone::try_from(zone)
        {
            properties.push(PresentationProperty::ExclusiveZone(zone));
        }
        if let Some(is_layer) = self.is_layer {
            properties.push(PresentationProperty::IsLayer(is_layer));
        }
        if let Some(namespace) = self.namespace {
            properties.push(PresentationProperty::Namespace(namespace));
        }
        if let Some(anchors) = self.anchors {
            properties.push(PresentationProperty::Anchors(anchors.0));
        }
        if let Some(margins) = self.margins {
            properties.push(PresentationProperty::Margins(margins.0));
        }
        if let Some(mode) = self.keyboard_interactivity {
            properties.push(PresentationProperty::KeyboardInteractivity(mode));
        }
        if let Some(flag) = self.on_all_workspaces {
            properties.push(PresentationProperty::OnAllWorkspaces(flag));
        }
        if let Some(names) = self.supported_properties {
            properties.push(PresentationProperty::SupportedProperties(SupportedProperties::from(names)));
        }
        if let Some(modes) = self.supported_modes {
            properties.push(PresentationProperty::SupportedModes(SupportedModes::from(modes)));
        }
        if let Some(layers) = self.supported_layers {
            properties.push(PresentationProperty::SupportedLayers(SupportedLayers::from(layers)));
        }
        properties
    }
}
