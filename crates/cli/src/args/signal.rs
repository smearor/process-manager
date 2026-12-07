//! `SignalArgs` - `signal` command arguments.

use process_manager_client::model::Signal;

use crate::args::SelectorArgs;
use crate::parse;

/// `signal <SIGNAL> <id|--label L>` - deliver a signal (required
/// positionals precede optional ones, so the signal comes first -
/// `signal SIGTERM 3`, mirroring `kill -s`).
#[derive(Debug, clap::Args)]
pub struct SignalArgs {
    /// Signal name as the schema spells it (`SIGTERM`, `SIGKILL`,
    /// `SIGHUP`, `SIGUSR1`, ...); underscores are optional.
    #[arg(value_parser = parse::signal)]
    pub signal: Signal,
    /// The process to signal.
    #[command(flatten)]
    pub selector: SelectorArgs,
}
