use async_graphql::SimpleObject;
use process_manager_model::DomainEvent;
use process_manager_model::EventKind;
use process_manager_model::ProcessEventData;
use process_manager_model::Rotation;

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
    /// The new view orientation - set only on `ROTATION_CHANGED`.
    pub rotation: Option<Rotation>,
}

impl ProcessEvent {
    /// Builds the synthetic lag notification carrying the drop count.
    pub fn lagged(skipped: u64) -> Self {
        Self {
            kind: EventKind::Lagged,
            skipped: Some(skipped),
            data: None,
            rotation: None,
        }
    }
}

impl From<&DomainEvent> for ProcessEvent {
    fn from(event: &DomainEvent) -> Self {
        Self {
            kind: event.kind(),
            skipped: None,
            data: Some(event.data().clone()),
            rotation: match event {
                DomainEvent::RotationChanged { rotation, .. } => Some(*rotation),
                _ => None,
            },
        }
    }
}
