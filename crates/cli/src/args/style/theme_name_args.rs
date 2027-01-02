//! `ThemeNameArgs` - `set-theme-name` arguments.

use crate::args::InstanceFlag;
use crate::args::SelectorFlags;
use process_manager_client::theme_model::ThemeName;
use std::str::FromStr;

/// `set-theme-name <id|--label> <name>`.
#[derive(Debug, clap::Args)]
pub struct ThemeNameArgs {
    /// The process to update.
    #[command(flatten)]
    pub selector: SelectorFlags,
    /// The contract instance to update (absent = canonical surface).
    #[command(flatten)]
    pub instance: InstanceFlag,
    /// The GTK theme name; the empty string resets to the default.
    #[arg(value_parser = ThemeName::from_str)]
    pub name: ThemeName,
}
