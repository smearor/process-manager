//! `process-manager-cli` - scriptable remote client for the daemon's
//! GraphQL endpoint.
//!
//! Every subcommand maps to one GraphQL operation: `list`/`show` to
//! the queries, the verb commands to the mutations, `events` to the
//! subscription and `rotation`/`style`/`surface` to the contract
//! setter batches. `shell-completions` is local - it generates from
//! the clap tree without a daemon connection.

mod args;
mod commands;
mod completions;
mod out;
mod parse;

use clap::Parser;
use miette::Context;
use miette::IntoDiagnostic;
use miette::Result;
use process_manager_client::Endpoint;
use process_manager_client::ProcessManagerClient;

#[tokio::main]
async fn main() -> Result<()> {
    let args = args::Cli::parse();
    // A local command: generating completions needs neither the async
    // dispatch nor a daemon connection.
    if let args::Command::ShellCompletions(action) = &args.command {
        return completions::run(action).into_diagnostic();
    }
    let endpoint = Endpoint::resolve(args.endpoint.clone());
    let client = ProcessManagerClient::new(endpoint).into_diagnostic().wrap_err("endpoint invalid")?;
    commands::run(&client, &args).await.into_diagnostic()
}
