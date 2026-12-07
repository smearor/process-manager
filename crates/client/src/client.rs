//! `ProcessManagerClient` - the type plus its transport core. The
//! method surface lives in the crate-root topic modules
//! `crate::queries`, `crate::mutations` and `crate::subscriptions`.

use std::time::Duration;

use cynic::Operation;
use cynic::QueryFragment;
use cynic::QueryVariables;
use cynic::schema::MutationRoot;
use reqwest::Client;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::ClientError;
use crate::ClientToken;
use crate::Endpoint;

/// Typed client for the daemon's GraphQL endpoint - every schema field
/// behind a method; model types in, model types out.
pub struct ProcessManagerClient {
    /// HTTP transport for queries and mutations.
    pub(crate) http: Client,
    /// `http(s)://host:port/graphql` endpoint URL - subscriptions
    /// derive the `ws(s)://` transport from it.
    pub(crate) endpoint: Endpoint,
    /// Bearer token for HTTP and the WS `connection_init` payload;
    /// `None` talks to a daemon with `security.auth.enabled = false`.
    pub(crate) token: Option<ClientToken>,
}

impl ProcessManagerClient {
    /// Builds a client for `endpoint` (`http://host:port/graphql` -
    /// `ws(s)://` is derived for subscriptions). The auth token is
    /// resolved from `client.toml`, then the daemon's
    /// `$XDG_RUNTIME_DIR/process-manager/auth.token` file.
    pub fn new(endpoint: impl Into<Endpoint>) -> Result<Self, ClientError> {
        Self::build(endpoint, ClientToken::resolve(None))
    }

    /// [`ProcessManagerClient::new`] against the default
    /// `127.0.0.1:7080` endpoint, token resolved as described there.
    pub fn new_default() -> Result<Self, ClientError> {
        Self::new(Endpoint::new(Endpoint::DEFAULT))
    }

    /// Builds a client with an explicit token - skips the config-file
    /// and token-file lookup.
    pub fn with_token(endpoint: impl Into<Endpoint>, token: impl Into<String>) -> Result<Self, ClientError> {
        Self::build(endpoint, Some(ClientToken::new(token)))
    }

    /// Builds a client that sends no credentials - for a daemon with
    /// `security.auth.enabled = false`.
    pub fn unauthenticated(endpoint: impl Into<Endpoint>) -> Result<Self, ClientError> {
        Self::build(endpoint, None)
    }

    /// Shared constructor tail: bounded timeouts so a hanging daemon
    /// surfaces as [`ClientError::Http`] instead of a stuck caller.
    fn build(endpoint: impl Into<Endpoint>, token: Option<ClientToken>) -> Result<Self, ClientError> {
        let http = Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(30))
            .build()?;
        Ok(Self {
            http,
            endpoint: endpoint.into(),
            token,
        })
    }

    /// Builds a cynic query operation for the `F` fragment and POSTs
    /// it, returning `data[field]` decoded - the transport for
    /// `cynic::QueryFragment`-derived queries.
    pub(crate) async fn call_query<F, V, T>(&self, field: &str, variables: V) -> Result<T, ClientError>
    where
        F: QueryFragment,
        F::SchemaType: cynic::schema::QueryRoot,
        V: QueryVariables,
        Operation<F, V>: Serialize,
        T: DeserializeOwned,
    {
        self.post_and_decode(&Operation::<F, V>::query(variables), field).await
    }

    /// Builds a cynic mutation operation for the `F` fragment and
    /// POSTs it, returning `data[field]` decoded - the transport for
    /// `cynic::QueryFragment`-derived mutations.
    pub(crate) async fn call_mutation<F, V, T>(&self, field: &str, variables: V) -> Result<T, ClientError>
    where
        F: QueryFragment,
        F::SchemaType: MutationRoot,
        V: QueryVariables,
        Operation<F, V>: Serialize,
        T: DeserializeOwned,
    {
        self.post_and_decode(&Operation::<F, V>::mutation(variables), field).await
    }

    /// Shared transport tail: POST the payload with Bearer auth,
    /// surface `errors` as [`ClientError::Graphql`], decode
    /// `data[field]` through serde.
    async fn post_and_decode<T: DeserializeOwned>(&self, payload: &impl Serialize, field: &str) -> Result<T, ClientError> {
        let mut request = self.http.post(self.endpoint.as_str()).json(payload);
        if let Some(token) = &self.token {
            request = request.bearer_auth(token.as_str());
        }
        let response = request.send().await?.error_for_status()?;
        let body: Value = response.json().await?;
        if let Some(errors) = body.get("errors") {
            return Err(ClientError::Graphql(errors.clone()));
        }
        let data = body.get("data").filter(|d| !d.is_null());
        let value = data.and_then(|d| d.get(field)).ok_or_else(|| match data {
            None => ClientError::NoData,
            Some(_) => ClientError::FieldNotFound(field.to_string()),
        })?;
        serde_json::from_value(value.clone()).map_err(ClientError::Decode)
    }
}
