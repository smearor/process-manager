//! `ProcessEventsFilter` - the variables for `processEvents`.

use cynic::QueryVariables;
use process_manager_model::EventKind;
use process_manager_model::Label;

/// Filter for the `processEvents` subscription - mirrors the schema
/// arguments; an explicitly empty `kinds` list is rejected by the
/// server (use `None` for all kinds).
#[derive(Debug, Default, Clone, QueryVariables)]
#[cynic(schema_module = "process_manager_model::schema", rename_all = "camelCase")]
pub struct ProcessEventsFilter {
    /// Event kinds to receive - `None` means all kinds.
    pub kinds: Option<Vec<EventKind>>,
    /// Narrow to one process label.
    pub label: Option<Label>,
}

impl ProcessEventsFilter {
    /// Every kind, unfiltered - the "give me everything" subscription.
    pub fn all() -> Self {
        Self::default()
    }

    /// Only events for processes under `label`, all kinds.
    pub fn label(label: &Label) -> Self {
        Self {
            kinds: None,
            label: Some(label.clone()),
        }
    }

    /// Only the given kinds, across all labels.
    pub fn kinds(kinds: impl Into<Vec<EventKind>>) -> Self {
        Self {
            kinds: Some(kinds.into()),
            label: None,
        }
    }
}
