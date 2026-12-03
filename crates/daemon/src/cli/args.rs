use crate::cli::Commands;
use clap::Parser;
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

    /// Override the GraphQL port from the config.
    #[arg(long, value_name = "port")]
    pub graphql_port: Option<u16>,

    /// Override the MCP port from the config.
    #[arg(long, value_name = "port")]
    pub mcp_port: Option<u16>,

    /// Log level filter (e.g. `debug`, `process_managerd=trace`);
    /// defaults to `RUST_LOG` or `info`.
    #[arg(long, value_name = "filter")]
    pub log_level: Option<String>,

    /// Service management commands; the daemon starts when absent.
    #[command(subcommand)]
    pub command: Option<Commands>,
}
