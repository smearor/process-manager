//! `ContractProfilesQuery` - the cynic fragment for the
//! `contractProfiles` query.

use cynic::QueryFragment;
use cynic::QueryVariables;
use process_manager_model::ApplicationKey;
use process_manager_model::ContractProfile;

/// Variables for `contractProfiles(application:)`.
#[derive(Debug, Clone, QueryVariables)]
#[cynic(schema_module = "process_manager_model::schema", rename_all = "camelCase")]
pub(crate) struct ContractProfilesVariables {
    /// The application whose profiles are listed.
    pub application: ApplicationKey,
}

/// Root-field wrapper for `contractProfiles(application)` - cynic
/// derives the document; the response decodes through
/// [`ContractProfile`]'s `Deserialize`.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "QueryRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema",
    variables = "ContractProfilesVariables"
)]
pub(crate) struct ContractProfilesQuery {
    /// `contractProfiles` field (`JSON` scalar mapped to
    /// `ContractProfile`).
    #[arguments(application: $application)]
    contract_profiles: Vec<ContractProfile>,
}

#[cfg(test)]
mod tests {
    use super::ContractProfilesQuery;
    use super::ContractProfilesVariables;
    use process_manager_model::ApplicationKey;

    /// The cynic-derived document declares the application argument.
    #[test]
    fn contract_profiles_document() {
        let variables = ContractProfilesVariables {
            application: ApplicationKey::new("dock").unwrap(),
        };
        let query = cynic::Operation::<ContractProfilesQuery, _>::query(variables).query.to_string();
        for field in ["$application: ApplicationKey!", "contractProfiles"] {
            assert!(query.contains(field), "missing {field} in: {query}");
        }
    }
}
