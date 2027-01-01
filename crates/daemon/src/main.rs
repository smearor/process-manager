//! `process-managerd` - session-scoped process manager daemon.
//!
//! Owns the `ProcessManager` and the `EngineRuntime` loop; the interface
//! servers (GraphQL, D-Bus, MCP) attach to the `EngineHandle` in later
//! phases. `SIGTERM`/`SIGINT` shut the runtime down and stop all managed
//! processes with the engine's escalation semantics.

mod cli;
mod config;
mod error;

use crate::cli::Args;
use crate::cli::Commands;
use crate::cli::ServiceAction;
use crate::config::DaemonConfig;
use clap::Parser;
use miette::IntoDiagnostic;
use miette::miette;
use process_manager_graphql::InterfaceAuth;
use process_manager_graphql::serve;
use process_manager_runtime::ControlCommand;
use process_manager_runtime::EngineRuntime;
use process_manager_runtime::RuntimeLoop;
use smearor_commons_daemon::AuthToken;
use smearor_commons_daemon::ServiceUnit;
use smearor_commons_daemon::init_tracing;
use smearor_commons_daemon::init_tracing_to;
use smearor_commons_daemon::sd_notify;
use smearor_commons_daemon::wait_for_shutdown_and_stopping;
use smearor_commons_xdg::AppDirs;
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use tokio::sync::Notify;
use tracing::info;
use tracing::warn;

/// The app name used for XDG directory resolution.
const APP_NAME: &str = "process-manager";

/// Reaper poll interval - bounds exit-detection latency.
const REAPER_INTERVAL: Duration = Duration::from_millis(100);

/// Snapshot/command loop interval - bounds `Running`/`Restarted` event
/// latency.
const LOOP_INTERVAL: Duration = Duration::from_millis(100);

#[tokio::main]
async fn main() -> miette::Result<()> {
    let cli = Args::parse();
    if cli.mcp_stdio {
        // Stdio serves MCP on stdout - tracing must go to stderr.
        init_tracing_to(std::io::stderr, cli.log_level.as_deref()).into_diagnostic()?;
    } else {
        init_tracing(cli.log_level.as_deref()).into_diagnostic()?;
    }

    if let Some(Commands::Service { action }) = cli.command {
        return run_service_action(action);
    }

    let dirs = AppDirs::new(APP_NAME);
    let mut config = DaemonConfig::load(cli.config.as_deref(), dirs.config_file("daemon.toml")).into_diagnostic()?;
    if let Some(address) = cli.graphql_listen {
        config.interfaces.graphql_listen = address;
    }
    if let Some(address) = cli.mcp_listen {
        config.interfaces.mcp_listen = address;
    }
    info!(
        "process-managerd starting (graphql={}, mcp={}, remote_mutation={:?}, max_processes={:?})",
        config.interfaces.graphql_listen, config.interfaces.mcp_listen, config.security.remote_mutation, config.limits.max_processes
    );

    let auth_token = if config.security.auth.enabled {
        let token = AuthToken::generate().into_diagnostic()?;
        match AuthToken::path(&dirs) {
            Some(path) => token.write(&path).into_diagnostic()?,
            None => warn!("$XDG_RUNTIME_DIR is not set - no auth token written; interface clients cannot read the credential"),
        }
        Some(token)
    } else {
        info!("interface auth disabled (security.auth.enabled = false)");
        None
    };

    let (mut runtime, handle) = EngineRuntime::with_reaper(REAPER_INTERVAL).into_diagnostic()?;
    match dirs.config_dir() {
        Some(dir) => {
            runtime
                .manager_mut()
                .set_profile_store(process_manager_engine::ContractProfileStore::new(dir.join("profiles")));
        }
        None => warn!("$XDG_CONFIG_HOME is not set - contract profiles are unavailable"),
    }
    let runtime_thread = thread::spawn(move || {
        runtime.run(LOOP_INTERVAL);
        runtime
    });
    info!("engine runtime started");

    let interface_auth = InterfaceAuth {
        token: auth_token,
        remote_mutation: config.security.remote_mutation,
        allowed_commands: config.security.allowed_commands,
    };
    // Wakes this task when an interface served a remote `Shutdown` - the
    // daemon then runs the same stop-all path a signal would trigger.
    let remote_shutdown = Arc::new(Notify::new());

    // Stdio mode: the MCP host spawned this daemon and owns stdin/stdout -
    // no HTTP/D-Bus interfaces; the task completes on client disconnect
    // and drives the shutdown below.
    let mcp_stdio_task = cli.mcp_stdio.then(|| {
        let mcp_handle = handle.clone();
        let mcp_auth = interface_auth.clone();
        tokio::spawn(async move {
            if let Err(error) = process_manager_mcp::serve_stdio(mcp_handle, mcp_auth).await {
                warn!(%error, "MCP stdio server failed");
            }
        })
    });

    if !cli.mcp_stdio {
        // Like D-Bus/MCP below: a failed serve (e.g. address in use) is
        // logged, not propagated - the daemon keeps running with its
        // remaining interfaces.
        // Shared between the D-Bus service (fills it once its session
        // connection exists) and GraphQL (resolvers merge live
        // `GetAll` results into `config`); stays empty headless.
        let contract_state = std::sync::Arc::new(std::sync::OnceLock::new());
        let graphql_addr = config.interfaces.graphql_listen;
        let graphql_handle = handle.clone();
        let graphql_auth = interface_auth.clone();
        let graphql_shutdown = remote_shutdown.clone();
        let graphql_contract_state = contract_state.clone();
        tokio::spawn(async move {
            if let Err(error) = serve(graphql_handle, graphql_addr, graphql_auth, graphql_shutdown, graphql_contract_state).await {
                warn!(%error, "GraphQL server failed");
            }
        });

        // D-Bus is session-bus scoped - a missing bus (headless) must not
        // kill the daemon, so a failed serve is logged, not propagated.
        let dbus_handle = handle.clone();
        let dbus_shutdown = remote_shutdown.clone();
        let bus_name = cli.dbus.clone().unwrap_or_else(|| process_manager_dbus::BUS_NAME.to_string());
        tokio::spawn(async move {
            if let Err(error) = process_manager_dbus::serve(dbus_handle, &bus_name, dbus_shutdown, contract_state).await {
                warn!(%error, "D-Bus service failed");
            }
        });

        let mcp_addr = config.interfaces.mcp_listen;
        let mcp_allowed_hosts = config.interfaces.mcp_allowed_hosts;
        let mcp_handle = handle.clone();
        let mcp_auth = interface_auth.clone();
        tokio::spawn(async move {
            if let Err(error) = process_manager_mcp::serve_http(mcp_handle, mcp_addr, mcp_auth, mcp_allowed_hosts).await {
                warn!(%error, "MCP HTTP server failed");
            }
        });
    }
    // Notifications are best-effort - a broken socket must not kill the daemon.
    if let Err(error) = sd_notify::ready() {
        warn!(%error, "sd_notify READY=1 failed");
    }

    tokio::select! {
        result = wait_for_shutdown_and_stopping() => {
            if let Err(error) = result {
                warn!(%error, "shutdown wait failed - stopping anyway");
            }
            info!("shutdown signal received");
        }
        _ = remote_shutdown.notified() => {
            info!("remote shutdown requested via interface");
        }
        _ = async {
            match mcp_stdio_task {
                Some(task) => drop(task.await),
                None => std::future::pending::<()>().await,
            }
        } => {
            info!("MCP stdio client disconnected - shutting down");
        }
    }

    if handle.try_send_command(ControlCommand::Shutdown).is_err() {
        warn!("engine runtime already exited");
    }
    let runtime = runtime_thread.join().map_err(|_| miette!("runtime thread panicked"))?;
    info!("stopping all managed processes");
    runtime.manager().stop_all();
    info!("process-managerd stopped");
    Ok(())
}

/// Installs or removes the `process-managerd` systemd user service -
/// the daemon does not start on this path.
fn run_service_action(action: ServiceAction) -> miette::Result<()> {
    let unit = ServiceUnit::new("process-managerd", "smearor process manager daemon");
    match action {
        ServiceAction::Install { now } => {
            let path = unit.install(now).into_diagnostic()?;
            info!("installed {}", path.display());
        }
        ServiceAction::Uninstall => {
            unit.uninstall().into_diagnostic()?;
            info!("uninstalled {}", unit.service_name());
        }
    }
    Ok(())
}
