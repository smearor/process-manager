//! Subcommand implementations - [`run`] dispatches the parsed
//! [`Command`] onto a shared [`ProcessManagerClient`]; each command
//! maps to one client call and renders via [`crate::out`].

mod events;
mod list;
mod profile;
mod restart;
mod rotation;
mod show;
mod shutdown;
mod signal;
mod start;
mod stop;
mod style;
mod surface;

use process_manager_client::ClientError;
use process_manager_client::ProcessManagerClient;

use crate::args::Cli;
use crate::args::Command;

/// Runs the selected subcommand.
pub async fn run(client: &ProcessManagerClient, args: &Cli) -> Result<(), ClientError> {
    match &args.command {
        Command::List => list::run(client, args.json).await,
        Command::Show(show) => show::run(client, show, args.json).await,
        Command::Start(start) => start::run(client, start, args.json).await,
        Command::Stop(stop) => stop::run(client, stop, args.json).await,
        Command::Restart(restart) => restart::run(client, restart, args.json).await,
        Command::Signal(signal) => signal::run(client, signal, args.json).await,
        Command::Events(events) => events::run(client, events, args.json).await,
        Command::Rotation(rotation) => rotation::run(client, rotation, args.json).await,
        Command::Style(style) => style::run(client, style, args.json).await,
        Command::Surface(surface) => surface::run(client, surface, args.json).await,
        Command::Profile(profile) => profile::run(client, profile, args.json).await,
        Command::Shutdown => shutdown::run(client, args.json).await,
        // `main` intercepts this local command before the runtime
        // starts - reaching it here is a no-op.
        Command::ShellCompletions(_) => Ok(()),
    }
}
