//! `ShowArgs` - `show` command arguments.

use crate::args::SelectorArgs;

/// `show <id|--label L>` - one process in detail.
#[derive(Debug, clap::Args)]
pub struct ShowArgs {
    /// The process to show.
    #[command(flatten)]
    pub selector: SelectorArgs,
}
