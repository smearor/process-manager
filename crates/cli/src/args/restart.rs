//! `RestartArgs` - `restart` command arguments.

use crate::args::SelectorArgs;

/// `restart <id|--label L>` - restart the selected process(es).
#[derive(Debug, clap::Args)]
pub struct RestartArgs {
    /// The process to restart.
    #[command(flatten)]
    pub selector: SelectorArgs,
}
