//! `ContractProfileQuery` - the cynic fragment for the
//! `contractProfile` query.

use cynic::QueryFragment;
use cynic::QueryVariables;
use process_manager_model::ApplicationKey;
use process_manager_model::ContractProfile;
use process_manager_model::ProfileName;

/// Variables for `contractProfile(application:, name:)`.
#[derive(Debug, Clone, QueryVariables)]
#[cynic(schema_module = "process_manager_model::schema", rename_all = "camelCase")]
pub(crate) struct ContractProfileVariables {
    /// The application directory the profile lives under.
    pub application: ApplicationKey,
    /// The profile's name.
    pub name: ProfileName,
}

/// Root-field wrapper for `contractProfile(application, name)` -
/// `null` when the profile does not exist; the response decodes
/// through [`ContractProfile`]'s `Deserialize`.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "QueryRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema",
    variables = "ContractProfileVariables"
)]
pub(crate) struct ContractProfileQuery {
    /// `contractProfile` field (`JSON` scalar mapped to
    /// `ContractProfile`).
    #[arguments(application: $application, name: $name)]
    contract_profile: Option<ContractProfile>,
}

#[cfg(test)]
mod tests {
    use super::ContractProfileQuery;
    use super::ContractProfileVariables;
    use process_manager_model::ApplicationKey;
    use process_manager_model::ProfileName;

    /// The cynic-derived document declares both arguments.
    #[test]
    fn contract_profile_document() {
        let variables = ContractProfileVariables {
            application: ApplicationKey::new("dock").unwrap(),
            name: ProfileName::new("tabletop").unwrap(),
        };
        let query = cynic::Operation::<ContractProfileQuery, _>::query(variables).query.to_string();
        for field in ["$application: ApplicationKey!", "$name: ProfileName!", "contractProfile"] {
            assert!(query.contains(field), "missing {field} in: {query}");
        }
    }
}
