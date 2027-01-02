//! `clap` argument tree - [`Cli`] + the [`Command`] enum live here;
//! each subcommand's args type sits in a matching file.

mod events;
mod profile;
mod report;
mod restart;
mod rotation;
mod selector;
mod show;
mod signal;
mod start;
mod stop;
mod style;
mod surface;

use clap::Parser;
use clap::Subcommand;

use crate::completions::ShellCompletionsAction;

pub use events::EventsArgs;
pub use profile::ProfileArgs;
pub use profile::ProfileCommand;
pub use report::ReportArgs;
pub use restart::RestartArgs;
pub use rotation::RotationArgs;
pub use rotation::RotationCommand;
pub use selector::InstanceFlag;
pub use selector::SelectorArgs;
pub use selector::SelectorFlags;
pub use show::ShowArgs;
pub use signal::SignalArgs;
pub use start::StartArgs;
pub use stop::StopArgs;
pub use style::StyleArgs;
pub use style::StyleCommand;
pub use surface::SurfaceArgs;
pub use surface::SurfaceCommand;

/// CLI client for the process-manager daemon's GraphQL endpoint.
#[derive(Debug, Parser)]
#[command(name = "process-manager-cli", version, about)]
pub struct Cli {
    /// Daemon endpoint (flag > `PROCESS_MANAGER_ENDPOINT` > client.toml
    /// > `http://127.0.0.1:7080/graphql`).
    #[arg(long, env = "PROCESS_MANAGER_ENDPOINT")]
    pub endpoint: Option<String>,
    /// Emit payloads as pretty JSON instead of the table/line format;
    /// `events` prints one JSON document per line.
    #[arg(long, global = true)]
    pub json: bool,
    /// The command to run.
    #[command(subcommand)]
    pub command: Command,
}

/// Top-level subcommands.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// List all managed processes.
    List,
    /// Show one process in detail.
    Show(ShowArgs),
    /// Spawn a process under the manager.
    Start(StartArgs),
    /// Stop a process (signals, waits, escalates).
    Stop(StopArgs),
    /// Restart a process, printing the new id.
    Restart(RestartArgs),
    /// Send a signal to a process.
    Signal(SignalArgs),
    /// Follow the live domain-event stream until Ctrl+C.
    Events(EventsArgs),
    /// `io.smearor.Rotation1` contract operations.
    Rotation(RotationArgs),
    /// `io.smearor.Style1` contract operations.
    Style(StyleArgs),
    /// `io.smearor.Surface1` contract operations.
    Surface(SurfaceArgs),
    /// Contract-profile save/apply/list/delete operations.
    Profile(ProfileArgs),
    /// Shut the daemon down (stops all managed processes first).
    Shutdown,
    /// Prints or installs shell completions - generated from the clap
    /// command tree, no daemon connection needed.
    #[command(subcommand)]
    ShellCompletions(ShellCompletionsAction),
}
