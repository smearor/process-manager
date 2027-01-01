use crate::cli::Commands;
use clap::Parser;
use smearor_commons_daemon::BusName;
use std::net::SocketAddr;
use std::path::PathBuf;

/// Session process manager daemon - owns the engine and serves the
/// GraphQL, D-Bus and MCP interfaces.
#[derive(Parser)]
#[command(name = "process-managerd", version, about)]
pub struct Args {
    /// Path to the daemon config file (default:
    /// `$XDG_CONFIG_HOME/process-manager/daemon.toml`).
    #[arg(long, value_name = "path")]
    pub config: Option<PathBuf>,

    /// Override the GraphQL listen address from the config
    /// (`http://ADDR/graphql`, subscriptions over `ws://ADDR/graphql`).
    /// Bare `--graphql-listen` binds the default `0.0.0.0:7080`.
    #[arg(long, num_args = 0..=1, default_missing_value = "0.0.0.0:7080")]
    pub graphql_listen: Option<SocketAddr>,

    /// Override the MCP streamable-HTTP listen address from the config.
    /// Bare `--mcp-listen` binds the default `0.0.0.0:7090`.
    #[arg(long, num_args = 0..=1, default_missing_value = "0.0.0.0:7090")]
    pub mcp_listen: Option<SocketAddr>,

    /// Serve `io.smearor.ProcessManager1` on the session bus under NAME -
    /// bare `--dbus` uses the service's default `BUS_NAME`. A custom
    /// name lets a second daemon instance coexist with the first; the
    /// well-known name syntax is validated at parse.
    #[arg(long, value_name = "NAME", num_args = 0..=1, default_missing_value = process_manager_dbus::BUS_NAME)]
    pub dbus: Option<BusName>,

    /// Serve MCP on stdin/stdout instead of the HTTP/D-Bus interfaces -
    /// for MCP hosts that spawn the daemon themselves. Logging goes to
    /// stderr in this mode (stdout is the MCP wire).
    #[arg(long)]
    pub mcp_stdio: bool,

    /// Log level filter (e.g. `debug`, `process-managerd=trace`);
    /// defaults to `RUST_LOG` or `info`.
    #[arg(long, value_name = "filter")]
    pub log_level: Option<String>,

    /// Service management commands; the daemon starts when absent.
    #[command(subcommand)]
    pub command: Option<Commands>,
}
