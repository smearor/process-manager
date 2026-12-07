//! `ProcessEventsSub` - the cynic fragment for the `processEvents`
//! subscription. The derive builds the document and checks every field
//! and argument against `schema.graphql` at compile time.

use cynic::QueryFragment;

use crate::subscriptions::process_events::query::ProcessEventsFilterFields;
use crate::wire::ProcessEventFields;

/// Root-field wrapper for the `processEvents` subscription.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "SubscriptionRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema",
    variables = "ProcessEventsFilter"
)]
pub(crate) struct ProcessEventsSub {
    /// `processEvents` field.
    #[arguments(kinds: $kinds, label: $label)]
    process_events: ProcessEventFields,
}

#[cfg(test)]
mod tests {
    use super::ProcessEventsSub;
    use crate::ProcessEventsFilter;
    use cynic::StreamingOperation;

    /// The cynic-derived document declares both schema arguments and
    /// selects the event payload fields.
    #[test]
    fn process_events_document() {
        let query = StreamingOperation::<ProcessEventsSub, _>::subscription(ProcessEventsFilter::all())
            .query()
            .to_string();
        for field in ["$kinds: [EventKind!]", "$label: Label", "processEvents", "kind", "skipped", "data"] {
            assert!(query.contains(field), "missing {field} in: {query}");
        }
    }
}
