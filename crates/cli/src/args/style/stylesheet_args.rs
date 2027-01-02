//! `StylesheetArgs` - `set-stylesheet` arguments.

use crate::args::InstanceFlag;
use crate::args::SelectorFlags;
use process_manager_client::theme_model::Stylesheet;
use std::str::FromStr;

/// `set-stylesheet <id|--label> <css>`.
#[derive(Debug, clap::Args)]
pub struct StylesheetArgs {
    /// The process to update.
    #[command(flatten)]
    pub selector: SelectorFlags,
    /// The contract instance to update (absent = canonical surface).
    #[command(flatten)]
    pub instance: InstanceFlag,
    /// Inline CSS; the empty string removes the stylesheet.
    #[arg(value_parser = Stylesheet::from_str)]
    pub css: Stylesheet,
}
