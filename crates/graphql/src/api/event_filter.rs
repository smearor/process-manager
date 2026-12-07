use std::collections::HashSet;

use process_manager_model::EventKind;
use process_manager_model::Label;

use super::ProcessEvent;

/// Server-side filter for `processEvents`: which event kinds pass plus
/// an optional `label` narrow. `LAGGED` notifications always pass - a
/// lag must reach the subscriber regardless of the requested kinds.
pub struct EventFilter {
    /// Requested kinds; `None` accepts every kind.
    kinds: Option<HashSet<EventKind>>,
    /// Only events for processes under this label pass.
    label: Option<Label>,
}

impl EventFilter {
    /// Builds the filter; an explicitly empty `kinds` is rejected by the
    /// resolver before this is constructed.
    pub fn new(kinds: Option<Vec<EventKind>>, label: Option<Label>) -> Self {
        Self {
            kinds: kinds.map(|kinds| kinds.into_iter().collect()),
            label,
        }
    }

    /// Whether `event` passes the kind and label checks.
    pub fn accepts(&self, event: &ProcessEvent) -> bool {
        if event.kind == EventKind::Lagged {
            return true;
        }
        if let Some(kinds) = &self.kinds
            && !kinds.contains(&event.kind)
        {
            return false;
        }
        if let Some(label) = &self.label
            && event.data.as_ref().is_none_or(|data| data.label != *label)
        {
            return false;
        }
        true
    }
}
