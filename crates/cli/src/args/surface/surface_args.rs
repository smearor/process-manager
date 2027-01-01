//! `SurfaceArgs` - the `surface` subcommand wrapper.

use crate::args::surface::SurfaceCommand;

/// `surface <subcommand>` - `io.smearor.Surface1` contract calls.
#[derive(Debug, clap::Args)]
pub struct SurfaceArgs {
    /// The contract operation.
    #[command(subcommand)]
    pub command: SurfaceCommand,
}
