//! `NamedColorsArgs` - `set-named-colors` arguments.

use crate::args::SelectorFlags;

/// `set-named-colors <id|--label> <NAME=COLOR>...`.
#[derive(Debug, clap::Args)]
pub struct NamedColorsArgs {
    /// The process to update.
    #[command(flatten)]
    pub selector: SelectorFlags,
    /// `NAME=COLOR` pairs (e.g. `accent=#dc0073`).
    #[arg(required = true)]
    pub colors: Vec<String>,
}
