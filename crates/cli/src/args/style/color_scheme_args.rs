//! `ColorSchemeArgs` - `set-color-scheme` arguments.

use crate::args::InstanceFlag;
use crate::args::SelectorFlags;
use crate::parse;
use process_manager_client::theme_model::ColorScheme;

/// `set-color-scheme <id|--label> <scheme>`.
#[derive(Debug, clap::Args)]
pub struct ColorSchemeArgs {
    /// The process to update.
    #[command(flatten)]
    pub selector: SelectorFlags,
    /// The contract instance to update (absent = canonical surface).
    #[command(flatten)]
    pub instance: InstanceFlag,
    /// default|prefer-light|prefer-dark|force-light|force-dark.
    #[arg(value_parser = parse::color_scheme)]
    pub scheme: ColorScheme,
}
