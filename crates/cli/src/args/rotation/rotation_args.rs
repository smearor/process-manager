//! `RotationArgs` - the `rotation` subcommand wrapper.

use crate::args::rotation::RotationCommand;

/// `rotation <subcommand>` - `io.smearor.Rotation1` contract calls.
#[derive(Debug, clap::Args)]
pub struct RotationArgs {
    /// The contract operation.
    #[command(subcommand)]
    pub command: RotationCommand,
}
