//! `SubscriptionStream` - the decoded event stream owning the
//! connection actor task: the actor drives socket I/O on the
//! runtime (keepalives get answered between consumer polls), and
//! dropping the stream aborts the actor and closes the socket.

use std::pin::Pin;
use std::task::Context;
use std::task::Poll;

use futures::StreamExt;
use futures::stream::BoxStream;
use futures_lite::Stream;
use tokio::task::JoinHandle;

use crate::ClientError;
use crate::ProcessEvent;

/// Decoded `processEvents` stream that owns the connection actor;
/// dropping it aborts the actor task and closes the socket.
pub(crate) struct SubscriptionStream {
    /// Decoded subscription items.
    inner: BoxStream<'static, Result<ProcessEvent, ClientError>>,
    /// The connection actor driving socket I/O on the runtime.
    actor: JoinHandle<()>,
}

impl SubscriptionStream {
    /// Wraps the decoded `inner` stream and its `actor` task.
    pub(crate) fn new(inner: BoxStream<'static, Result<ProcessEvent, ClientError>>, actor: JoinHandle<()>) -> Self {
        Self { inner, actor }
    }
}

impl Stream for SubscriptionStream {
    type Item = Result<ProcessEvent, ClientError>;

    /// Delegates to the wrapped subscription stream.
    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        self.inner.poll_next_unpin(cx)
    }
}

impl Drop for SubscriptionStream {
    /// Aborts the actor task - its `Drop` closes the socket.
    fn drop(&mut self) {
        self.actor.abort();
    }
}
