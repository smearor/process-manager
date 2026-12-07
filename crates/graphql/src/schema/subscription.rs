use async_graphql::Context;
use async_graphql::Result;
use async_graphql::Subscription;
use futures_core::Stream;
use process_manager_model::EventKind;
use process_manager_model::Label;
use process_manager_runtime::EngineHandle;
use tokio_stream::StreamExt;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::wrappers::errors::BroadcastStreamRecvError;

use crate::GraphqlError;
use crate::api::EventFilter;
use crate::api::ProcessEvent;

/// Live process-event stream.
///
/// Streams are deltas only - a client needing initial state runs the
/// `processes` query first, then subscribes. Broadcast lag surfaces as a
/// synthetic `LAGGED` event carrying `skipped`, never a silent gap.
pub struct SubscriptionRoot;

impl SubscriptionRoot {
    /// Maps the domain-event broadcast into the wire event type,
    /// translating lag into a `LAGGED` notification and applying the
    /// kind/label filter.
    fn stream(handle: &EngineHandle, filter: EventFilter) -> impl Stream<Item = ProcessEvent> {
        BroadcastStream::new(handle.subscribe())
            .filter_map(|result| match result {
                Ok(event) => Some(ProcessEvent::from(&event)),
                Err(BroadcastStreamRecvError::Lagged(skipped)) => Some(ProcessEvent::lagged(skipped)),
            })
            .filter(move |event| filter.accepts(event))
    }
}

#[Subscription]
impl SubscriptionRoot {
    /// Domain events for managed processes. `kinds` narrows to specific
    /// `EventKind`s (omitted = all kinds, empty list rejected); `label`
    /// narrows to one process group.
    async fn process_events(&self, ctx: &Context<'_>, kinds: Option<Vec<EventKind>>, label: Option<Label>) -> Result<impl Stream<Item = ProcessEvent>> {
        if kinds.as_ref().is_some_and(Vec::is_empty) {
            return Err(GraphqlError::EmptyKindsFilter.into_error());
        }
        let handle = ctx.data::<EngineHandle>()?;
        Ok(Self::stream(handle, EventFilter::new(kinds, label)))
    }
}
