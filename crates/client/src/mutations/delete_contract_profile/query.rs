//! `DeleteContractProfileMutation` - the cynic fragment for
//! `deleteContractProfile`.

use cynic::QueryFragment;
use cynic::QueryVariables;
use process_manager_model::ApplicationKey;
use process_manager_model::ProfileName;

/// Variables for `deleteContractProfile(application:, name:)`.
#[derive(Debug, Clone, QueryVariables)]
#[cynic(schema_module = "process_manager_model::schema", rename_all = "camelCase")]
pub(crate) struct DeleteContractProfileVariables {
    /// The application directory the profile lives under.
    pub application: ApplicationKey,
    /// The profile's name.
    pub name: ProfileName,
}

/// Root-field wrapper for the `deleteContractProfile` mutation.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "MutationRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema",
    variables = "DeleteContractProfileVariables"
)]
pub(crate) struct DeleteContractProfileMutation {
    /// `deleteContractProfile` field - `false` when the profile did
    /// not exist.
    #[arguments(application: $application, name: $name)]
    delete_contract_profile: bool,
}

#[cfg(test)]
mod tests {
    use super::DeleteContractProfileMutation;
    use super::DeleteContractProfileVariables;
    use process_manager_model::ApplicationKey;
    use process_manager_model::ProfileName;

    /// The cynic-derived document declares both arguments.
    #[test]
    fn delete_contract_profile_document() {
        let variables = DeleteContractProfileVariables {
            application: ApplicationKey::new("dock").unwrap(),
            name: ProfileName::new("tabletop").unwrap(),
        };
        let query = cynic::Operation::<DeleteContractProfileMutation, _>::mutation(variables).query.to_string();
        for field in ["$application: ApplicationKey!", "$name: ProfileName!", "deleteContractProfile"] {
            assert!(query.contains(field), "missing {field} in: {query}");
        }
    }
}
