//! `TungsteniteConnection` - the `tokio-tungstenite` socket adapted
//! to `graphql-ws-client`'s [`Connection`] trait; frame and error
//! mapping live here.

use futures::FutureExt;
use futures::SinkExt;
use futures_lite::stream::StreamExt;
use graphql_ws_client::Connection;
use graphql_ws_client::Error;
use graphql_ws_client::Message;
use tokio::net::TcpStream;
use tokio::sync::oneshot;
use tokio_tungstenite::MaybeTlsStream;
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::HeaderValue;

use crate::ClientError;
use crate::Endpoint;
use crate::ws::message;

/// `tokio-tungstenite` socket adapted to `graphql-ws-client`'s
/// [`Connection`] trait - message and error mapping live here.
pub(crate) struct TungsteniteConnection {
    /// The connected `graphql-transport-ws` socket.
    socket: WebSocketStream<MaybeTlsStream<TcpStream>>,
    /// Fires once the first `subscribe` frame has been written to the
    /// socket - `subscribe()` awaits the receiver so its resolution
    /// means the server got the operation.
    subscribe_sent: Option<oneshot::Sender<()>>,
}

impl TungsteniteConnection {
    /// Opens the `graphql-transport-ws` socket to `endpoint`; the
    /// receiver resolves once the first `subscribe` frame left the
    /// socket (or errors if the connection died first).
    pub(crate) async fn connect(endpoint: &Endpoint) -> Result<(Self, oneshot::Receiver<()>), ClientError> {
        let mut request = endpoint.ws_url().into_client_request()?;
        request
            .headers_mut()
            .insert("Sec-WebSocket-Protocol", HeaderValue::from_static("graphql-transport-ws"));
        let (socket, _) = connect_async(request).await?;
        let (subscribe_sent, notified) = oneshot::channel();
        Ok((
            Self {
                socket,
                subscribe_sent: Some(subscribe_sent),
            },
            notified,
        ))
    }
}

impl Connection for TungsteniteConnection {
    /// Converts inbound tungstenite frames into
    /// `graphql-ws-client` [`Message`]s; transport errors terminate
    /// the stream.
    fn receive(&mut self) -> impl Future<Output = Option<Message>> + Send {
        self.socket
            .next()
            .map(|item| item.and_then(Result::ok).map(message::to_protocol))
            .map(Option::flatten)
    }

    /// Converts outbound [`Message`]s into tungstenite frames; a
    /// completed `subscribe` write notifies the channel handed out by
    /// [`TungsteniteConnection::connect`].
    async fn send(&mut self, message: Message) -> Result<(), Error> {
        let is_subscribe = matches!(&message, Message::Text(text) if message::is_subscribe(text));
        self.socket
            .send(message::into_frame(message))
            .await
            .map_err(|error| Error::Send(error.to_string()))?;
        if is_subscribe && let Some(sender) = self.subscribe_sent.take() {
            let _ = sender.send(());
        }
        Ok(())
    }
}
