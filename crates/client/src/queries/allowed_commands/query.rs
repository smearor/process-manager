//! `AllowedCommandsQuery` - the cynic fragment for the
//! `allowedCommands` query.

use cynic::QueryFragment;

/// Root-field wrapper for the `allowedCommands` query - cynic
/// derives the document and checks the field against
/// `schema.graphql` at compile time.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "QueryRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema"
)]
pub(crate) struct AllowedCommandsQuery {
    /// `allowedCommands` field.
    allowed_commands: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::AllowedCommandsQuery;

    /// The cynic-derived document selects `allowedCommands`.
    #[test]
    fn allowed_commands_document() {
        let query = cynic::Operation::<AllowedCommandsQuery>::query(()).query.to_string();
        assert!(query.contains("allowedCommands"), "missing field in: {query}");
    }
}
