//! `ApplicationsQuery` - the cynic fragment for the `applications`
//! query.

use cynic::QueryFragment;

use crate::wire::DesktopApplicationFields;

/// Root-field wrapper for the `applications` query - cynic derives
/// the document and checks every selected field against
/// `schema.graphql` at compile time. The fields are selection markers
/// only - the response decodes through the model's `Deserialize`.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "QueryRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema"
)]
pub(crate) struct ApplicationsQuery {
    /// `applications` field.
    applications: Vec<DesktopApplicationFields>,
}

#[cfg(test)]
mod tests {
    use super::ApplicationsQuery;

    /// The cynic-derived document selects the `DesktopApplication`
    /// wire fields.
    #[test]
    fn applications_document() {
        let query = cynic::Operation::<ApplicationsQuery>::query(()).query.to_string();
        for field in ["applications", "name", "command", "args", "icon"] {
            assert!(query.contains(field), "missing {field} in: {query}");
        }
    }
}
