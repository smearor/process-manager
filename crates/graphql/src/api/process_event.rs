use async_graphql::Json;
use async_graphql::SimpleObject;
use process_manager_model::DomainEvent;
use process_manager_model::EventKind;
use process_manager_model::ProcessEventData;
use process_manager_model::ProcessMetrics;
use smearor_presentation_model::PresentationProperty;
use smearor_rotation_model::RotationProperty;
use smearor_theme_model::StyleProperty;
use smearor_translucency_model::SurfaceProperty;

/// A domain event on the `processEvents` subscription stream.
///
/// Regular events carry [`ProcessEventData`] in `data`; the synthetic
/// `LAGGED` event reports `skipped` instead and signals the subscriber
/// to re-read the `processes` snapshot - it is emitted when the
/// broadcast channel dropped events faster than the stream consumed them.
#[derive(SimpleObject)]
pub struct ProcessEvent {
    /// The domain event kind; `LAGGED` is synthetic and never emitted by
    /// the engine itself.
    pub kind: EventKind,
    /// Number of dropped events - set only on `LAGGED`.
    pub skipped: Option<u64>,
    /// The process context; `null` on `LAGGED`.
    pub data: Option<ProcessEventData>,
    /// The changed `io.smearor.Rotation1` property with its new value -
    /// set only on `ROTATION_CHANGED` (usually `{"rotation": 90}`).
    pub rotation_property: Option<Json<RotationProperty>>,
    /// The changed `io.smearor.Style1` property with its new value -
    /// set only on `STYLE_CHANGED`.
    pub style_property: Option<Json<StyleProperty>>,
    /// The changed `io.smearor.Surface1` property with its new value -
    /// set only on `SURFACE_CHANGED`.
    pub surface_property: Option<Json<SurfaceProperty>>,
    /// The changed `io.smearor.Presentation1` property with its new
    /// value - set only on `PRESENTATION_CHANGED`.
    pub presentation_property: Option<Json<PresentationProperty>>,
    /// The latest `/proc` utilization sample - set only on `METRICS`.
    pub metrics: Option<ProcessMetrics>,
}

impl ProcessEvent {
    /// Builds the synthetic lag notification carrying the drop count.
    pub fn lagged(skipped: u64) -> Self {
        Self {
            kind: EventKind::Lagged,
            skipped: Some(skipped),
            data: None,
            rotation_property: None,
            style_property: None,
            surface_property: None,
            presentation_property: None,
            metrics: None,
        }
    }
}

impl From<&DomainEvent> for ProcessEvent {
    fn from(event: &DomainEvent) -> Self {
        Self {
            kind: event.kind(),
            skipped: None,
            data: Some(event.data().clone()),
            rotation_property: match event {
                DomainEvent::RotationChanged { property, .. } => Some(Json(property.clone())),
                _ => None,
            },
            style_property: match event {
                DomainEvent::StyleChanged { property, .. } => Some(Json(property.clone())),
                _ => None,
            },
            surface_property: match event {
                DomainEvent::SurfaceChanged { property, .. } => Some(Json(property.clone())),
                _ => None,
            },
            presentation_property: match event {
                DomainEvent::PresentationChanged { property, .. } => Some(Json(property.clone())),
                _ => None,
            },
            metrics: match event {
                DomainEvent::Metrics { metrics, .. } => Some(*metrics),
                _ => None,
            },
        }
    }
}
