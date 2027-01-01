//! `SaveContractProfileMutation` - the cynic fragment for
//! `saveContractProfile`.

use cynic::QueryFragment;
use cynic::QueryVariables;
use process_manager_model::ProcessId;
use process_manager_model::ProfileName;

/// Variables for `saveContractProfile(id:, name:)`.
#[derive(Debug, Clone, QueryVariables)]
#[cynic(schema_module = "process_manager_model::schema", rename_all = "camelCase")]
pub(crate) struct SaveContractProfileVariables {
    /// The process whose desired contract state is captured.
    pub id: ProcessId,
    /// The profile's name.
    pub name: ProfileName,
}

/// Root-field wrapper for the `saveContractProfile` mutation.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "MutationRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema",
    variables = "SaveContractProfileVariables"
)]
pub(crate) struct SaveContractProfileMutation {
    /// `saveContractProfile` field.
    #[arguments(id: $id, name: $name)]
    save_contract_profile: bool,
}

#[cfg(test)]
mod tests {
    use super::SaveContractProfileMutation;
    use super::SaveContractProfileVariables;
    use process_manager_model::ProcessId;
    use process_manager_model::ProfileName;

    /// The cynic-derived document declares id and name arguments.
    #[test]
    fn save_contract_profile_document() {
        let variables = SaveContractProfileVariables {
            id: ProcessId::new(1),
            name: ProfileName::new("tabletop").unwrap(),
        };
        let query = cynic::Operation::<SaveContractProfileMutation, _>::mutation(variables).query.to_string();
        for field in ["$id: ProcessId!", "$name: ProfileName!", "saveContractProfile"] {
            assert!(query.contains(field), "missing {field} in: {query}");
        }
    }
}
