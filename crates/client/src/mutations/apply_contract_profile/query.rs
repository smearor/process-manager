//! `ApplyContractProfileMutation` - the cynic fragment for
//! `applyContractProfile`.

use cynic::QueryFragment;
use cynic::QueryVariables;
use process_manager_model::Label;
use process_manager_model::ProcessId;
use process_manager_model::ProfileName;

/// Variables for `applyContractProfile(label:, name:)`.
#[derive(Debug, Clone, QueryVariables)]
#[cynic(schema_module = "process_manager_model::schema", rename_all = "camelCase")]
pub(crate) struct ApplyContractProfileVariables {
    /// The label whose processes receive the profile.
    pub label: Label,
    /// The profile's name.
    pub name: ProfileName,
}

/// Root-field wrapper for the `applyContractProfile` mutation.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "MutationRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema",
    variables = "ApplyContractProfileVariables"
)]
pub(crate) struct ApplyContractProfileMutation {
    /// `applyContractProfile` field - the ids of the processes the
    /// profile was applied to.
    #[arguments(label: $label, name: $name)]
    apply_contract_profile: Vec<ProcessId>,
}

#[cfg(test)]
mod tests {
    use super::ApplyContractProfileMutation;
    use super::ApplyContractProfileVariables;
    use process_manager_model::Label;
    use process_manager_model::ProfileName;

    /// The cynic-derived document declares label and name arguments.
    #[test]
    fn apply_contract_profile_document() {
        let variables = ApplyContractProfileVariables {
            label: Label::new("dock"),
            name: ProfileName::new("tabletop").unwrap(),
        };
        let query = cynic::Operation::<ApplyContractProfileMutation, _>::mutation(variables).query.to_string();
        for field in ["$label: Label!", "$name: ProfileName!", "applyContractProfile"] {
            assert!(query.contains(field), "missing {field} in: {query}");
        }
    }
}
