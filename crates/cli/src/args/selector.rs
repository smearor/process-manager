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

/// Exactly-one-of selector for contract setters: `--id` or `--label`
/// flags. An optional positional `id` can't precede a setter's
/// required value positional (clap orders required positionals
/// first), so the setters use flags.
#[derive(Debug, clap::Args)]
#[group(required = true, multiple = false)]
pub struct SelectorFlags {
    /// The process id (or pass `--label` instead).
    #[arg(long)]
    pub id: Option<u64>,
    /// Select every process running under this label.
    #[arg(long)]
    pub label: Option<String>,
}

impl SelectorArgs {
    /// Maps the clap-guaranteed one-of onto the client selector.
    pub fn to_selector(&self) -> Option<ProcessSelector> {
        selector(self.id, self.label.as_deref())
    }
}

impl SelectorFlags {
    /// Maps the clap-guaranteed one-of onto the client selector.
    pub fn to_selector(&self) -> Option<ProcessSelector> {
        selector(self.id, self.label.as_deref())
    }
}

/// Shared `id`-or-`label` mapping for both selector shapes.
fn selector(id: Option<u64>, label: Option<&str>) -> Option<ProcessSelector> {
    id.map(|id| ProcessSelector::id(id.into()))
        .or_else(|| label.map(|label| ProcessSelector::label(&Label::new(label))))
}
