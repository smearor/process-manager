//! `ProfileArgs` - the `profile` subcommand wrapper.

use crate::args::profile::ProfileCommand;

/// `profile <subcommand>` - contract-profile operations.
#[derive(Debug, clap::Args)]
pub struct ProfileArgs {
    /// The profile operation.
    #[command(subcommand)]
    pub command: ProfileCommand,
}
