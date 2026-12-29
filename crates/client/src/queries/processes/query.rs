//! `ProcessesQuery` - the cynic fragment for the `processes` query.

use cynic::QueryFragment;

use crate::wire::ProcessFields;

/// Root-field wrapper for the `processes` query - cynic derives the
/// document and checks every selected field against `schema.graphql`
/// at compile time. The fields are selection markers only - the
/// response decodes through the model's `Deserialize`.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "QueryRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema"
)]
pub(crate) struct ProcessesQuery {
    /// `processes` field.
    processes: Vec<ProcessFields>,
}

#[cfg(test)]
mod tests {
    use super::ProcessesQuery;

    /// The cynic-derived document selects the `Process` wire fields.
    #[test]
    fn processes_document() {
        let query = cynic::Operation::<ProcessesQuery>::query(()).query.to_string();
        for field in [
            "processes",
            "id",
            "pid",
            "programName",
            "label",
            "terminateOnExit",
            "state",
            "spawnSequence",
            "config",
            "capabilities",
            "rotationSupportedProperties",
            "surfaceSupportedProperties",
            "presentationSupportedModes",
        ] {
            assert!(query.contains(field), "missing {field} in: {query}");
        }
    }
}
