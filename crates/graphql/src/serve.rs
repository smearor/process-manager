use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::OnceLock;

use async_graphql::Data;
use async_graphql::http::ALL_WEBSOCKET_PROTOCOLS;
use async_graphql::http::GraphiQLSource;
use async_graphql_axum::GraphQL;
use async_graphql_axum::GraphQLProtocol;
use async_graphql_axum::GraphQLWebSocket;
use axum::Router;
use axum::extract::Request;
use axum::extract::State;
use axum::extract::ws::WebSocketUpgrade;
use axum::http::StatusCode;
use axum::http::header::AUTHORIZATION;
use axum::middleware;
use axum::middleware::Next;
use axum::response::Html;
use axum::response::IntoResponse;
use axum::response::Response;
use axum::routing::get;
use axum::routing::post_service;
use process_manager_runtime::EngineHandle;
use tokio::net::TcpListener;
use tokio::sync::Notify;
use tracing::info;

use super::EngineSchema;
use super::GraphqlError;
use super::InterfaceAuth;
use super::MutationRoot;
use super::QueryRoot;
use super::SubscriptionRoot;

/// Builds the engine schema with the runtime handle and the interface
/// auth policy in its data. `contract_state` is the D-Bus service's
/// live-read handle - published only once the session connection
/// exists, so the lock may stay empty on bus-less hosts.
pub fn build_schema(
    handle: EngineHandle,
    auth: InterfaceAuth,
    remote_shutdown: Arc<Notify>,
    contract_state: Arc<OnceLock<process_manager_dbus::ContractStateSource>>,
) -> EngineSchema {
    EngineSchema::build(QueryRoot, MutationRoot, SubscriptionRoot)
        .data(handle)
        .data(auth)
        .data(remote_shutdown)
        .data(contract_state)
        .finish()
}

/// Serves the GraphQL endpoint bound to `addr`.
///
/// Routes: `GET /` serves GraphiQL, `POST /graphql` executes queries and
/// mutations behind the Bearer-token check, `GET /graphql` upgrades to
/// `graphql-transport-ws` for subscriptions whose `connection_init`
/// payload must carry `authToken`.
pub async fn serve(
    handle: EngineHandle,
    addr: SocketAddr,
    auth: InterfaceAuth,
    remote_shutdown: Arc<Notify>,
    contract_state: Arc<OnceLock<process_manager_dbus::ContractStateSource>>,
) -> io::Result<()> {
    let schema = build_schema(handle, auth.clone(), remote_shutdown, contract_state);
    let app = Router::new()
        .route("/", get(graphiql))
        .route(
            "/graphql",
            post_service(GraphQL::new(schema.clone())).route_layer(middleware::from_fn_with_state(auth.clone(), bearer_auth)),
        )
        .route("/graphql", get(graphql_ws).with_state((schema, auth)));
    let listener = TcpListener::bind(addr).await?;
    info!(%addr, "GraphQL endpoint listening");
    axum::serve(listener, app).await
}

/// Enforces `Authorization: Bearer <token>` on the HTTP route; skipped
/// when auth is disabled (`InterfaceAuth::token == None`).
async fn bearer_auth(State(auth): State<InterfaceAuth>, request: Request, next: Next) -> Result<Response, StatusCode> {
    if auth.accepts_bearer(request.headers().get(AUTHORIZATION).and_then(|value| value.to_str().ok())) {
        Ok(next.run(request).await)
    } else {
        Err(StatusCode::UNAUTHORIZED)
    }
}

/// Upgrades to `graphql-transport-ws`; authentication happens in the
/// protocol's `connection_init` message because WebSocket upgrade headers
/// cannot be set by every client.
async fn graphql_ws(ws: WebSocketUpgrade, protocol: GraphQLProtocol, State((schema, auth)): State<(EngineSchema, InterfaceAuth)>) -> impl IntoResponse {
    ws.protocols(ALL_WEBSOCKET_PROTOCOLS).on_upgrade(move |stream| {
        GraphQLWebSocket::new(stream, schema, protocol)
            .on_connection_init(move |payload| {
                let auth = auth.clone();
                async move {
                    if auth.accepts_token(payload.get("authToken").and_then(|value| value.as_str())) {
                        Ok(Data::default())
                    } else {
                        Err(GraphqlError::Unauthorized.into_error())
                    }
                }
            })
            .serve()
    })
}

/// GraphiQL IDE for manual queries during development.
async fn graphiql() -> impl IntoResponse {
    Html(GraphiQLSource::build().endpoint("/graphql").subscription_endpoint("/graphql").finish())
}

#[cfg(test)]
mod tests {
    use super::*;
    use process_manager_engine::ProcessManager;
    use process_manager_runtime::EngineRuntime;
    use process_manager_runtime::RuntimeLoop;
    use std::collections::HashSet;
    use std::sync::OnceLock;
    use std::time::Duration;

    /// Auth with no token and the permissive `Token` policy - exercises
    /// the schema without the credential layer.
    fn open_auth() -> InterfaceAuth {
        InterfaceAuth {
            token: None,
            remote_mutation: process_manager_runtime::RemoteMutationPolicy::Token,
            allowed_commands: HashSet::new(),
        }
    }

    fn test_runtime() -> (EngineRuntime, EngineHandle) {
        let (_sender, receiver) = std::sync::mpsc::channel();
        EngineRuntime::new(ProcessManager::new(), receiver)
    }

    /// Drives the runtime like the daemon's engine loop - command replies
    /// only resolve once the loop has drained the control channel.
    async fn pump_until(runtime: &mut EngineRuntime, deadline_ms: u64) {
        for _ in 0..deadline_ms {
            runtime.pump();
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    }

    #[test]
    fn schema_sdl_matches_checked_in_document() {
        let schema = EngineSchema::build(QueryRoot, MutationRoot, SubscriptionRoot).finish();
        assert_eq!(schema.sdl().trim_end(), include_str!("../schema.graphql").trim_end());
    }

    #[tokio::test]
    async fn processes_query_reads_the_snapshot() {
        let (mut runtime, handle) = test_runtime();
        let schema = build_schema(handle, open_auth(), Arc::new(Notify::new()), Arc::new(OnceLock::new()));
        runtime.pump();

        let result = schema.execute("{ processes { id label programName state } }").await;
        assert!(result.errors.is_empty(), "errors: {:?}", result.errors);
        let data = result.data.into_json().expect("data as json");
        assert_eq!(data["processes"].as_array().map(Vec::len), Some(0));
    }

    #[tokio::test]
    async fn start_process_mutation_reaches_the_control_channel() {
        let (mut runtime, handle) = test_runtime();
        let schema = build_schema(handle, open_auth(), Arc::new(Notify::new()), Arc::new(OnceLock::new()));

        let pending = tokio::spawn(async move {
            schema
                .execute(r#"mutation { startProcess(label: "apps", input: { command: "/bin/true" }) }"#)
                .await
        });
        pump_until(&mut runtime, 500).await;
        let result = pending.await.expect("mutation task");
        assert!(result.errors.is_empty(), "errors: {:?}", result.errors);
        let data = result.data.into_json().expect("data as json");
        assert!(data["startProcess"].is_number(), "expected ProcessId, got: {data}");
    }

    #[tokio::test]
    async fn process_mutations_require_a_selector() {
        let (_runtime, handle) = test_runtime();
        let schema = build_schema(handle, open_auth(), Arc::new(Notify::new()), Arc::new(OnceLock::new()));
        // `process` requires `id`, `processes` requires `label`.
        let result = schema.execute("mutation { process { stop } }").await;
        assert!(!result.errors.is_empty(), "errors: {:?}", result.errors);
        let result = schema.execute("mutation { processes { stop } }").await;
        assert!(!result.errors.is_empty(), "errors: {:?}", result.errors);
        // `stop` is a `ProcessMutation` field - absent on the `Process` query type.
        let result = schema.execute("{ process(id: 1) { stop } }").await;
        assert!(!result.errors.is_empty(), "errors: {:?}", result.errors);
    }

    #[tokio::test]
    async fn mutations_rejected_under_remote_mutation_off() {
        let (_runtime, handle) = test_runtime();
        let auth = InterfaceAuth {
            token: None,
            remote_mutation: process_manager_runtime::RemoteMutationPolicy::Off,
            allowed_commands: HashSet::new(),
        };
        let schema = build_schema(handle, auth, Arc::new(Notify::new()), Arc::new(OnceLock::new()));
        let result = schema
            .execute(r#"mutation { startProcess(label: "a", input: { command: "/bin/true" }) }"#)
            .await;
        let error = result
            .errors
            .iter()
            .find(|e| e.message.contains("mutations are disabled"))
            .expect("policy error");
        let code = error.extensions.as_ref().and_then(|ext| ext.get("code"));
        assert_eq!(code.map(|v| v.to_string()).as_deref(), Some("\"FORBIDDEN\""));
        // Queries still pass - the policy gates mutations, not reads.
        let result = schema.execute("{ processes { id } }").await;
        assert!(result.errors.is_empty(), "errors: {:?}", result.errors);
    }

    #[tokio::test]
    async fn process_instances_field_resolves() {
        let (mut runtime, handle) = test_runtime();
        let schema = build_schema(handle, open_auth(), Arc::new(Notify::new()), Arc::new(OnceLock::new()));

        let pending = tokio::spawn({
            let schema = schema.clone();
            async move {
                schema
                    .execute(r#"mutation { startProcess(label: "apps", input: { command: "/bin/true" }) }"#)
                    .await
            }
        });
        pump_until(&mut runtime, 500).await;
        let data = pending.await.expect("mutation task").data.into_json().expect("data as json");
        let id = data["startProcess"].as_u64().expect("ProcessId");

        let result = schema
            .execute(format!(
                "{{ process(id: {id}) {{ contracts {{ surface {{ supportedProperties }} }} instances {{ id capabilities contracts {{ surface {{ supportedProperties }} }} }} }} }}"
            ))
            .await;
        assert!(result.errors.is_empty(), "errors: {:?}", result.errors);
        let data = result.data.into_json().expect("data as json");
        assert_eq!(data["process"]["instances"].as_array().map(Vec::len), Some(0));
        assert!(data["process"]["contracts"]["surface"].is_object());
    }

    #[tokio::test]
    async fn allowlist_rejects_undeclared_commands() {
        let (_runtime, handle) = test_runtime();
        let auth = InterfaceAuth {
            token: None,
            remote_mutation: process_manager_runtime::RemoteMutationPolicy::Allowlist,
            allowed_commands: HashSet::from(["mpvpaper".to_string()]),
        };
        let schema = build_schema(handle, auth, Arc::new(Notify::new()), Arc::new(OnceLock::new()));
        let result = schema.execute(r#"mutation { startProcess(label: "a", input: { command: "/bin/sh" }) }"#).await;
        let error = result.errors.iter().find(|e| e.message.contains("allowed_commands")).expect("allowlist error");
        let code = error.extensions.as_ref().and_then(|ext| ext.get("code"));
        assert_eq!(code.map(|v| v.to_string()).as_deref(), Some("\"FORBIDDEN\""));
    }

    #[tokio::test]
    async fn process_events_rejects_an_empty_kinds_filter() {
        use tokio_stream::StreamExt;
        let (_runtime, handle) = test_runtime();
        let schema = build_schema(handle, open_auth(), Arc::new(Notify::new()), Arc::new(OnceLock::new()));
        let mut stream = schema.execute_stream("subscription { processEvents(kinds: []) { kind } }");
        let response = tokio::time::timeout(Duration::from_secs(2), stream.next())
            .await
            .expect("response within timeout")
            .expect("a response item");
        assert!(response.errors.iter().any(|e| e.message.contains("kinds")), "errors: {:?}", response.errors);
    }

    #[tokio::test]
    async fn http_bearer_check_and_ws_init_check() {
        use axum::http::HeaderValue;
        let token = smearor_commons_daemon::AuthToken::generate().expect("token");
        let auth = InterfaceAuth {
            token: Some(token.clone()),
            remote_mutation: process_manager_runtime::RemoteMutationPolicy::Token,
            allowed_commands: HashSet::new(),
        };
        let mut headers = axum::http::HeaderMap::new();
        assert!(!auth.accepts_bearer(headers.get(AUTHORIZATION).and_then(|value| value.to_str().ok())));
        headers.insert(
            axum::http::header::AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {}", token.as_str())).expect("header"),
        );
        assert!(auth.accepts_bearer(headers.get(AUTHORIZATION).and_then(|value| value.to_str().ok())));
        let auth_of = |payload: serde_json::Value| auth.accepts_token(payload.get("authToken").and_then(|value| value.as_str()));
        assert!(!auth_of(serde_json::json!({})));
        assert!(!auth_of(serde_json::json!({ "authToken": "wrong" })));
        assert!(auth_of(serde_json::json!({ "authToken": token.as_str() })));
    }
}
