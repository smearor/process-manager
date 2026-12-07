//! `SelectorArgs` - the shared `id`-positional/`--label` choice for
//! commands targeting processes (`show`, `stop`, `restart`, `signal`).

use process_manager_client::ProcessSelector;
use process_manager_client::model::Label;

/// Exactly-one-of selector: positional process id or `--label`.
#[derive(Debug, clap::Args)]
#[group(required = true, multiple = false)]
pub struct SelectorArgs {
    /// The process id (or pass `--label` instead).
    pub id: Option<u64>,
    /// Select every process running under this label.
    #[arg(long)]
    pub label: Option<String>,
}

impl SelectorArgs {
    /// Maps the clap-guaranteed one-of onto the client selector.
    pub fn to_selector(&self) -> Option<ProcessSelector> {
        self.id
            .map(|id| ProcessSelector::id(id.into()))
            .or_else(|| self.label.as_ref().map(|label| ProcessSelector::label(&Label::new(label))))
    }
}
