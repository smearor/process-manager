use crate::cli::Commands;
use clap::Parser;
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
    /// bare `--dbus` uses the default `io.smearor.ProcessManager`. A custom
    /// name lets a second daemon instance coexist with the first.
    #[arg(long, value_name = "NAME", num_args = 0..=1, default_missing_value = "io.smearor.ProcessManager")]
    pub dbus: Option<String>,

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
