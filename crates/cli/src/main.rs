//! `process-manager-cli` - scriptable remote client for the daemon's
//! GraphQL endpoint.

mod args;
mod commands;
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
    let endpoint = Endpoint::resolve(args.endpoint.clone());
    let client = ProcessManagerClient::new(endpoint).into_diagnostic().wrap_err("endpoint invalid")?;
    commands::run(&client, &args).await.into_diagnostic()
}
