//! `serve_stdio`/`serve_http` - the two MCP transports.
//!
//! stdio is unauthenticated (the MCP host spawns the server itself);
//! streamable HTTP requires the session bearer token like the GraphQL
//! endpoint.

use crate::ProcessManagerMcp;
use axum::Router;
use axum::extract::Request;
use axum::extract::State;
use axum::http::StatusCode;
use axum::http::header::AUTHORIZATION;
use axum::middleware;
use axum::middleware::Next;
use axum::response::Response;
use process_manager_runtime::EngineHandle;
use process_manager_runtime::InterfaceAuth;
use rmcp::ServiceExt;
use rmcp::transport::stdio;
use rmcp::transport::streamable_http_server::StreamableHttpServerConfig;
use rmcp::transport::streamable_http_server::StreamableHttpService;
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing::info;

/// Serves MCP on stdin/stdout until the client disconnects.
///
/// Only usable when the daemon writes no other output to stdout - the
/// `--mcp-stdio` mode initializes tracing to stderr for this reason.
pub async fn serve_stdio(handle: EngineHandle, auth: InterfaceAuth) -> io::Result<()> {
    let service = ProcessManagerMcp::new(handle, auth).serve(stdio()).await.map_err(io::Error::other)?;
    service.waiting().await.map_err(io::Error::other)?;
    Ok(())
}

/// Serves the MCP streamable-HTTP endpoint on `/mcp` behind the
/// `Authorization: Bearer` check.
///
/// `extra_allowed_hosts` extends the Host-header allowlist (the rmcp
/// DNS-rebinding guard) beyond loopback and the bound address - remote
/// clients dialing e.g. `192.168.178.81:7090` otherwise get `403`. Entries
/// accept `host` (any port) or `host:port`.
pub async fn serve_http(handle: EngineHandle, addr: SocketAddr, auth: InterfaceAuth, extra_allowed_hosts: Vec<String>) -> io::Result<()> {
    // The default host allowlist is localhost-only - the bound address
    // must be allowed explicitly (both `host` and `host:port` forms).
    let mut allowed_hosts = vec![
        "localhost".to_string(),
        "127.0.0.1".to_string(),
        "::1".to_string(),
        addr.ip().to_string(),
        addr.to_string(),
    ];
    allowed_hosts.extend(extra_allowed_hosts);
    let mcp_auth = auth.clone();
    let service = StreamableHttpService::new(
        move || Ok(ProcessManagerMcp::new(handle.clone(), auth.clone())),
        Arc::new(LocalSessionManager::default()),
        StreamableHttpServerConfig::default().with_allowed_hosts(allowed_hosts),
    );
    let app = Router::new()
        .route_service("/mcp", service)
        .route_layer(middleware::from_fn_with_state(mcp_auth, bearer_auth));
    let listener = TcpListener::bind(addr).await?;
    info!(%addr, "MCP endpoint listening");
    axum::serve(listener, app).await
}

/// Rejects `/mcp` requests whose `Authorization: Bearer` token does not
/// match the session token - open access when auth is disabled
/// (`InterfaceAuth::token == None`).
async fn bearer_auth(State(auth): State<InterfaceAuth>, request: Request, next: Next) -> Result<Response, StatusCode> {
    if auth.accepts_bearer(request.headers().get(AUTHORIZATION).and_then(|value| value.to_str().ok())) {
        Ok(next.run(request).await)
    } else {
        Err(StatusCode::UNAUTHORIZED)
    }
}
