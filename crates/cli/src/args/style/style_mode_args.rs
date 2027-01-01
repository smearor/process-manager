//! `StyleModeArgs` - `set-style-mode` arguments.

use crate::args::SelectorFlags;
use crate::parse;
use process_manager_client::theme_model::StyleMode;

/// `set-style-mode <id|--label> <mode>`.
#[derive(Debug, clap::Args)]
pub struct StyleModeArgs {
    /// The process to update.
    #[command(flatten)]
    pub selector: SelectorFlags,
    /// none|fixed|remember|follow.
    #[arg(value_parser = parse::style_mode)]
    pub mode: StyleMode,
}
