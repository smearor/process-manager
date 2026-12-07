//! `graphql-transport-ws` subscription transport - `connection`
//! adapts the `tokio-tungstenite` socket to `graphql-ws-client`,
//! `operation` decodes `next` frame payloads, `api` runs the
//! subscription (with and without reconnect).

mod connection;
mod message;
mod operation;
mod stream;

pub(crate) mod api;

pub(crate) use api::subscribe;
pub(crate) use api::subscribe_reconnecting;
