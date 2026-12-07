//! `ProcessQuery` - the cynic fragment for the `process` query.

use cynic::QueryFragment;

use crate::selector::ProcessSelectorFields;
use crate::wire::ProcessFields;

/// Root-field wrapper for the `process` query - the `id`/`label`
/// arguments come from [`ProcessSelector`].
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "QueryRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema",
    variables = "ProcessSelector"
)]
pub(crate) struct ProcessQuery {
    /// `process` field - `[Process!]!`, empty when nothing matches.
    #[arguments(id: $id, label: $label)]
    process: Vec<ProcessFields>,
}

#[cfg(test)]
mod tests {
    use super::ProcessQuery;
    use crate::ProcessSelector;
    use process_manager_model::ProcessId;

    /// The cynic-derived document declares both selector arguments.
    #[test]
    fn process_document() {
        let query = cynic::Operation::<ProcessQuery, _>::query(ProcessSelector::id(ProcessId::new(1)))
            .query
            .to_string();
        for field in ["$id: ProcessId", "$label: Label", "process", "programName", "config"] {
            assert!(query.contains(field), "missing {field} in: {query}");
        }
    }
}
