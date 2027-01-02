//! `FillStrategyArgs` - `set-fill-strategy` arguments.

use crate::args::InstanceFlag;
use crate::args::SelectorFlags;
use crate::parse;
use process_manager_client::rotation_model::FillStrategy;

/// `set-fill-strategy <id|--label> <strategy>`.
#[derive(Debug, clap::Args)]
pub struct FillStrategyArgs {
    /// The process to update.
    #[command(flatten)]
    pub selector: SelectorFlags,
    /// The contract instance to update (absent = canonical surface).
    #[command(flatten)]
    pub instance: InstanceFlag,
    /// fit|cover|clamp.
    #[arg(value_parser = parse::fill_strategy)]
    pub strategy: FillStrategy,
}
