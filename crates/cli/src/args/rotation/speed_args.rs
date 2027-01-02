//! `SpeedArgs` - `set-animation-speed-ms` arguments.

use crate::args::InstanceFlag;
use crate::args::SelectorFlags;
use crate::parse;
use smearor_commons_timing::Milliseconds;

/// `set-animation-speed-ms <id|--label> <ms>`.
#[derive(Debug, clap::Args)]
pub struct SpeedArgs {
    /// The process to update.
    #[command(flatten)]
    pub selector: SelectorFlags,
    /// The contract instance to update (absent = canonical surface).
    #[command(flatten)]
    pub instance: InstanceFlag,
    /// Duration in milliseconds.
    #[arg(value_parser = parse::milliseconds)]
    pub ms: Milliseconds,
}
