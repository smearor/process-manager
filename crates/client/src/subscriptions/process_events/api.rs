//! `event_stream()`/`events()` methods of [`ProcessManagerClient`].

use cynic::StreamingOperation;
use futures_lite::Stream;

use crate::ClientError;
use crate::ProcessEvent;
use crate::ProcessManagerClient;
use crate::subscriptions::process_events::ProcessEventsFilter;
use crate::subscriptions::process_events::sub::ProcessEventsSub;
use crate::ws::subscribe;
use crate::ws::subscribe_reconnecting;

impl ProcessManagerClient {
    /// Filtered domain-event stream (`processEvents` subscription) -
    /// a single WebSocket connection; transport failures end the
    /// stream. For a stream that reconnects with backoff use
    /// [`ProcessManagerClient::events`].
    pub async fn event_stream(&self, filter: &ProcessEventsFilter) -> Result<impl Stream<Item = Result<ProcessEvent, ClientError>> + 'static, ClientError> {
        let operation = StreamingOperation::<ProcessEventsSub, _>::subscription(filter.clone());
        let payload = serde_json::to_value(operation).map_err(ClientError::Decode)?;
        subscribe(&self.endpoint, self.token.as_ref(), "processEvents", payload).await
    }

    /// Domain-event stream that survives transport failures - on a
    /// dropped connection it reconnects with exponential backoff
    /// (250 ms doubling up to 5 s) and resumes the subscription.
    ///
    /// A gap between disconnect and reconnect loses events - after a
    /// reconnect, re-read [`ProcessManagerClient::processes`] to
    /// resynchronize (the stream does not synthesize a `LAGGED` item).
    /// The first connection failure surfaces as the returned `Err` -
    /// subsequent drops continue inside the stream.
    pub async fn events(&self, filter: &ProcessEventsFilter) -> Result<impl Stream<Item = Result<ProcessEvent, ClientError>> + 'static, ClientError> {
        let operation = StreamingOperation::<ProcessEventsSub, _>::subscription(filter.clone());
        let payload = serde_json::to_value(operation).map_err(ClientError::Decode)?;
        // Fail fast on an unreachable daemon or a rejected token -
        // only drops of an established connection are retried.
        let initial = subscribe(&self.endpoint, self.token.as_ref(), "processEvents", payload.clone()).await?;
        Ok(subscribe_reconnecting(self.endpoint.clone(), self.token.clone(), "processEvents", payload, initial))
    }
}
