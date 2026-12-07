//! `StartProcessMutation` - the cynic fragment for `startProcess`.

use cynic::QueryFragment;

use crate::mutations::start_process::variables::StartProcessVariablesFields;

/// Root-field wrapper for the `startProcess` mutation.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "MutationRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema",
    variables = "StartProcessVariables"
)]
pub(crate) struct StartProcessMutation {
    /// `startProcess` field.
    #[arguments(label: $label, input: $input)]
    start_process: process_manager_model::ProcessId,
}

#[cfg(test)]
mod tests {
    use super::StartProcessMutation;
    use crate::mutations::start_process::variables::StartProcessVariables;
    use process_manager_model::Label;
    use process_manager_model::StartProcessArgs;

    /// The cynic-derived document declares label and input arguments.
    #[test]
    fn start_process_document() {
        let variables = StartProcessVariables {
            label: Label::new("test"),
            input: StartProcessArgs::default(),
        };
        let query = cynic::Operation::<StartProcessMutation, _>::mutation(variables).query.to_string();
        for field in ["$label: Label!", "$input: ProcessConfigInput!", "startProcess"] {
            assert!(query.contains(field), "missing {field} in: {query}");
        }
    }
}
