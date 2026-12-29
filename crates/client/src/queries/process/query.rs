//! `ProcessQuery`/`ProcessByLabelQuery` - the cynic fragments for the
//! `process`/`processes` queries.

use cynic::QueryFragment;

use crate::selector::LabelFilterVariablesFields;
use crate::selector::ProcessIdVariablesFields;
use crate::wire::ProcessFields;

/// Root-field wrapper for `process(id)` - `null` when the id is
/// unknown.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "QueryRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema",
    variables = "ProcessIdVariables"
)]
pub(crate) struct ProcessQuery {
    /// `process` field - `Process`, `null` when nothing matches.
    #[arguments(id: $id)]
    process: Option<ProcessFields>,
}

/// Root-field wrapper for `processes(label)` - every process under
/// the label.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "QueryRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "process_manager_model::schema",
    variables = "LabelFilterVariables"
)]
pub(crate) struct ProcessByLabelQuery {
    /// `processes` field.
    #[arguments(label: $label)]
    processes: Vec<ProcessFields>,
}

#[cfg(test)]
mod tests {
    use super::ProcessByLabelQuery;
    use super::ProcessQuery;
    use crate::selector::LabelFilterVariables;
    use crate::selector::ProcessIdVariables;
    use process_manager_model::Label;
    use process_manager_model::ProcessId;

    /// The cynic-derived document declares the id argument.
    #[test]
    fn process_document() {
        let query = cynic::Operation::<ProcessQuery, _>::query(ProcessIdVariables { id: ProcessId::new(1) })
            .query
            .to_string();
        for field in ["$id: ProcessId!", "process", "programName", "config", "capabilities"] {
            assert!(query.contains(field), "missing {field} in: {query}");
        }
    }

    /// The cynic-derived document declares the label argument.
    #[test]
    fn process_by_label_document() {
        let query = cynic::Operation::<ProcessByLabelQuery, _>::query(LabelFilterVariables { label: Some(Label::new("x")) })
            .query
            .to_string();
        for field in ["$label: Label", "processes", "programName", "config"] {
            assert!(query.contains(field), "missing {field} in: {query}");
        }
    }
}
