//! `ServerHandler` impl for [`ProcessManagerMcp`] - server info,
//! resource listing/reading/templates, `subscriptions/listen` support,
//! and the merged tool router.

use crate::server::ProcessManagerMcp;
use crate::server::helpers::json_pretty;
use crate::server::helpers::resource;
use process_manager_model::DomainEvent;
use rmcp::ErrorData;
use rmcp::ServerHandler;
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::model::ListResourceTemplatesResult;
use rmcp::model::ListResourcesResult;
use rmcp::model::PaginatedRequestParams;
use rmcp::model::ReadResourceRequestParams;
use rmcp::model::ReadResourceResponse;
use rmcp::model::ReadResourceResult;
use rmcp::model::ResourceContents;
use rmcp::model::ResourceTemplate;
use rmcp::model::ServerCapabilities;
use rmcp::model::ServerConfig;
use rmcp::model::SubscriptionFilter;
use rmcp::service::RequestContext;
use rmcp::service::RoleServer;
use rmcp::service::SubscriptionContext;
use rmcp::tool_handler;
use tokio::sync::broadcast::error::RecvError;
use tracing::warn;

/// Resource URI listing all managed processes.
const URI_PROCESSES: &str = "processmanager://processes";

/// URI prefix for single-process resources
/// (`processmanager://process/<id>`).
const URI_PROCESS_PREFIX: &str = "processmanager://process/";

/// Resource URI reporting the effective start policy -
/// `security.remote_mutation` plus the `security.allowed_commands`
/// allowlist enforced under `remote_mutation = "allowlist"`.
const URI_ALLOWED_COMMANDS: &str = "processmanager://allowed-commands";

/// Resource URI listing the desktop applications discovered on the
/// daemon's host - XDG `Type=Application` `.desktop` entries as
/// spawnable `name`/`command`/`args`/`icon` records.
const URI_APPLICATIONS: &str = "processmanager://applications";

/// URI template advertised for single-process resources.
const URI_PROCESS_TEMPLATE: &str = "processmanager://process/{id}";

/// Resource URIs that emit `notifications/resources/updated` - every
/// resource backed by a [`DomainEvent`].
const SUBSCRIBABLE_URIS: [&str; 1] = [URI_PROCESSES];

/// Maps one domain event onto the resource URIs it invalidates - the
/// process list plus the affected process's own URI.
fn resource_uris(event: &DomainEvent) -> Vec<String> {
    let data = event.data();
    vec![URI_PROCESSES.to_string(), format!("{URI_PROCESS_PREFIX}{}", data.id.raw())]
}

impl ProcessManagerMcp {
    /// Merges every topic router into the server-wide tool router.
    fn tool_router() -> ToolRouter<Self> {
        Self::process_router()
    }
}

#[tool_handler]
impl ServerHandler for ProcessManagerMcp {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_resources()
                .enable_resources_subscribe()
                .build(),
        )
        .with_instructions(
            "Session process manager. Tools expose process control \
             (start_process, stop_process, restart_process, send_signal, \
             stop_label, restart_label) and live state (list_processes); \
             stop_label, restart_label) and live state (list_processes); \
             resources under processmanager:// provide read-only \
             snapshots (processes, per-process detail, allowed-commands); \
             subscriptions push notifications/resources/updated \
             for the process URIs.",
        )
    }

    fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ListResourcesResult, ErrorData>> + Send + '_ {
        std::future::ready(Ok(ListResourcesResult::with_all_items(vec![
            resource(URI_PROCESSES, "processes", "All managed processes with state and configuration"),
            resource(
                URI_ALLOWED_COMMANDS,
                "allowed-commands",
                "Effective start policy: security.remote_mutation plus the security.allowed_commands allowlist enforced under remote_mutation = \"allowlist\"",
            ),
            resource(
                URI_APPLICATIONS,
                "applications",
                "Desktop applications installed on the daemon's host (XDG .desktop entries) - spawnable name/command/args/icon records for start_process",
            ),
        ])))
    }

    fn list_resource_templates(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ListResourceTemplatesResult, ErrorData>> + Send + '_ {
        std::future::ready(Ok(ListResourceTemplatesResult::with_all_items(vec![
            ResourceTemplate::new(URI_PROCESS_TEMPLATE, "process").with_description("One managed process by id"),
        ])))
    }

    fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ReadResourceResponse, ErrorData>> + Send + '_ {
        let handle = self.handle.clone();
        let mut allowed_commands = self.auth.allowed_commands.iter().cloned().collect::<Vec<String>>();
        allowed_commands.sort();
        let remote_mutation = self.auth.remote_mutation;
        async move {
            let snapshot = handle.snapshot();
            let body = match request.uri.as_str() {
                URI_PROCESSES => json_pretty(&snapshot.state)?,
                URI_ALLOWED_COMMANDS => json_pretty(&serde_json::json!({
                    "remote_mutation": remote_mutation,
                    "allowed_commands": allowed_commands,
                }))?,
                URI_APPLICATIONS => json_pretty(&process_manager_applications::scan())?,
                uri if uri.starts_with(URI_PROCESS_PREFIX) => {
                    let raw = uri.trim_start_matches(URI_PROCESS_PREFIX);
                    let Ok(id) = raw.parse::<u64>() else {
                        return Err(ErrorData::invalid_params(format!("invalid process id: {raw}"), None));
                    };
                    let Some(process) = snapshot.state.iter().find(|info| info.id.raw() == id) else {
                        return Err(ErrorData::resource_not_found(format!("no process with id {id}"), None));
                    };
                    json_pretty(process)?
                }
                uri => {
                    return Err(ErrorData::resource_not_found(format!("unknown resource: {uri}"), None));
                }
            };
            Ok(ReadResourceResult::new(vec![ResourceContents::text(body, request.uri).with_mime_type("application/json")]).into())
        }
    }

    /// Accepts the requested URIs that map onto a domain event - the
    /// SDK intersects this with the requested filter and the advertised
    /// `resources.subscribe` capability.
    fn accepted_subscription_filter(&self, requested: &SubscriptionFilter) -> Option<SubscriptionFilter> {
        let uris = requested
            .resource_subscriptions
            .iter()
            .flatten()
            .filter(|uri| SUBSCRIBABLE_URIS.contains(&uri.as_str()) || uri.starts_with(URI_PROCESS_PREFIX))
            .cloned()
            .collect::<Vec<_>>();
        Some(SubscriptionFilter::builder().resource_subscriptions(uris).build())
    }

    /// Forwards domain events as `notifications/resources/updated` for
    /// the process list and the affected process URI until the
    /// subscription is cancelled or the event stream closes.
    fn listen(&self, context: SubscriptionContext) -> impl Future<Output = Result<(), ErrorData>> + Send + '_ {
        let handle = self.handle.clone();
        async move {
            let sink = context.sink().clone();
            let mut events = handle.subscribe();
            loop {
                tokio::select! {
                    biased;
                    _ = context.cancelled() => break,
                    event = events.recv() => match event {
                        Ok(event) => {
                            for uri in resource_uris(&event) {
                                if let Err(error) = sink.notify_resource_updated(uri).await {
                                    warn!(%error, "resource update notification failed");
                                }
                            }
                        }
                        Err(RecvError::Lagged(skipped)) => {
                            warn!(skipped, "MCP subscription lagged");
                        }
                        Err(RecvError::Closed) => break,
                    }
                }
            }
            Ok(())
        }
    }
}
