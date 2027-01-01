//! `BoolArgs` - the shared boolean-setter arguments.

use crate::args::SelectorFlags;
use clap::ArgAction;
use clap::Args;

/// `<id|--label> <bool>` - shared by the boolean setters.
#[derive(Debug, Args)]
pub struct BoolArgs {
    /// The process to update.
    #[command(flatten)]
    pub selector: SelectorFlags,
    /// true|false.
    #[arg(action = ArgAction::Set, value_parser = clap::builder::BoolishValueParser::new())]
    pub enabled: bool,
}
