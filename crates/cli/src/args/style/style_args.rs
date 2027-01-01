//! `StyleArgs` - the `style` subcommand wrapper.

use crate::args::style::StyleCommand;

/// `style <subcommand>` - `io.smearor.Style1` contract calls.
#[derive(Debug, clap::Args)]
pub struct StyleArgs {
    /// The contract operation.
    #[command(subcommand)]
    pub command: StyleCommand,
}
