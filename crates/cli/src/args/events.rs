//! `EventsArgs` - `events` command arguments.

use process_manager_client::model::EventKind;

use crate::parse;

/// `events [--kind K]... [--label L]` - follow the event stream.
#[derive(Debug, clap::Args)]
pub struct EventsArgs {
    /// Only show these event kinds (repeatable; schema names like
    /// `SPAWNED`, `SIGNAL_SENT`, `HEALTH_CHECK_FAILED` - default: all).
    #[arg(long, value_parser = parse::event_kind)]
    pub kind: Vec<EventKind>,
    /// Only show events for processes under this label.
    #[arg(long)]
    pub label: Option<String>,
}
