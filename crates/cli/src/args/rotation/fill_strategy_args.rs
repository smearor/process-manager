//! `FillStrategyArgs` - `set-fill-strategy` arguments.

use crate::args::SelectorFlags;
use crate::parse;
use process_manager_client::rotation_model::FillStrategy;

/// `set-fill-strategy <id|--label> <strategy>`.
#[derive(Debug, clap::Args)]
pub struct FillStrategyArgs {
    /// The process to update.
    #[command(flatten)]
    pub selector: SelectorFlags,
    /// fit|cover|clamp.
    #[arg(value_parser = parse::fill_strategy)]
    pub strategy: FillStrategy,
}
