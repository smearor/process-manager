//! `StopArgs` - `stop` command arguments.

use crate::args::SelectorArgs;

/// `stop <id|--label L>` - stop the selected process(es).
#[derive(Debug, clap::Args)]
pub struct StopArgs {
    /// The process to stop.
    #[command(flatten)]
    pub selector: SelectorArgs,
}
