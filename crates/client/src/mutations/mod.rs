//! Mutation methods of [`crate::ProcessManagerClient`] - one module
//! per schema field; `rotation`/`style`/`surface` group the contract
//! setters of their `io.smearor.*` interface.

/// Generates the cynic fragments, variables, reply type and the
/// `ProcessManagerClient` method for one `ProcessMutation` setter
/// field. Each `mod <field> { #[arguments(...)] <var>: <ty>, ... }`
/// entry produces `process(id) { <field>(args) }` and
/// `processes(label) { <field>(args) }` operations - the method
/// returns `true` when every selected process acknowledged. Every
/// setter also carries the optional `instance` selector; `None`
/// addresses the canonical contract surface.
macro_rules! contract_setters {
    ($( $(#[$doc:meta])* mod $field:ident { # [ arguments ( $($inner:tt)* ) ] $( $vname:ident : $vty:ty ),* $(,)? } )*) => {
        $(
            /// Fragments, variables and the reply type of the setter.
            pub(crate) mod $field {
                use cynic::QueryFragment;
                use cynic::QueryVariables;
                use process_manager_model::InstanceId;
                use process_manager_model::Label;
                use process_manager_model::ProcessId;
                use serde::Deserialize;

                /// Variables for `process(id) { … }`.
                #[derive(Debug, Clone, QueryVariables)]
                #[cynic(schema_module = "process_manager_model::schema", rename_all = "camelCase")]
                pub(crate) struct IdVariables {
                    $( pub $vname: $vty, )*
                    /// The process id.
                    pub id: ProcessId,
                    /// The addressed contract instance - `None` selects
                    /// the canonical surface.
                    pub instance: Option<InstanceId>,
                }

                /// Variables for `processes(label) { … }`.
                #[derive(Debug, Clone, QueryVariables)]
                #[cynic(schema_module = "process_manager_model::schema", rename_all = "camelCase")]
                pub(crate) struct LabelVariables {
                    $( pub $vname: $vty, )*
                    /// The label.
                    pub label: Label,
                    /// The addressed contract instance - `None` selects
                    /// the canonical surface.
                    pub instance: Option<InstanceId>,
                }

                /// Selection on `ProcessMutation` under an id selector.
                #[allow(dead_code)]
                #[derive(QueryFragment)]
                #[cynic(
                    graphql_type = "ProcessMutation",
                    schema_path = "../graphql/schema.graphql",
                    schema_module = "process_manager_model::schema",
                    variables = "IdVariables"
                )]
                pub(crate) struct IdFields {
                    /// The setter result.
                    #[arguments(instance: $instance, $($inner)*)]
                    pub(crate) $field: bool,
                }

                /// Selection on `ProcessMutation` under a label selector.
                #[allow(dead_code)]
                #[derive(QueryFragment)]
                #[cynic(
                    graphql_type = "ProcessMutation",
                    schema_path = "../graphql/schema.graphql",
                    schema_module = "process_manager_model::schema",
                    variables = "LabelVariables"
                )]
                pub(crate) struct LabelFields {
                    /// The setter result.
                    #[arguments(instance: $instance, $($inner)*)]
                    pub(crate) $field: bool,
                }

                /// Root-field wrapper for `process(id) { <field> }`.
                #[allow(dead_code)]
                #[derive(QueryFragment)]
                #[cynic(
                    graphql_type = "MutationRoot",
                    schema_path = "../graphql/schema.graphql",
                    schema_module = "process_manager_model::schema",
                    variables = "IdVariables"
                )]
                pub(crate) struct Mutation {
                    /// `process` field.
                    #[arguments(id: $id)]
                    process: IdFields,
                }

                /// Root-field wrapper for `processes(label) { <field> }`.
                #[allow(dead_code)]
                #[derive(QueryFragment)]
                #[cynic(
                    graphql_type = "MutationRoot",
                    schema_path = "../graphql/schema.graphql",
                    schema_module = "process_manager_model::schema",
                    variables = "LabelVariables"
                )]
                pub(crate) struct ProcessesMutation {
                    /// `processes` field.
                    #[arguments(label: $label)]
                    processes: Vec<LabelFields>,
                }

                /// Decode target for `data.process`/`data.processes[*]`.
                #[derive(Debug, Deserialize)]
                #[serde(rename_all = "camelCase")]
                pub(crate) struct Reply {
                    /// The setter result.
                    pub $field: bool,
                }
            }

            impl crate::ProcessManagerClient {
                $(#[$doc])*
                pub async fn $field(&self, selector: &crate::ProcessSelector, instance: Option<process_manager_model::InstanceId> $(, $vname: impl Into<$vty> )*) -> Result<bool, crate::ClientError> {
                    $( let $vname: $vty = $vname.into(); )*
                    match selector.id {
                        Some(id) if selector.label.is_none() => {
                            let reply: $field::Reply = self
                                .call_mutation::<$field::Mutation, _, _>("process", $field::IdVariables { id, instance $(, $vname )* })
                                .await?;
                            Ok(reply.$field)
                        }
                        _ => {
                            let label = selector.label.clone().unwrap_or_else(|| process_manager_model::Label::new(""));
                            let replies: Vec<$field::Reply> = self
                                .call_mutation::<$field::ProcessesMutation, _, _>("processes", $field::LabelVariables { label, instance $(, $vname )* })
                                .await?;
                            Ok(replies.iter().all(|reply| reply.$field))
                        }
                    }
                }
            }
        )*
    };
}

pub(crate) mod apply_contract_profile;
pub(crate) mod delete_contract_profile;
pub(crate) mod presentation;
pub(crate) mod restart_process;
pub(crate) mod rotation;
pub(crate) mod save_contract_profile;
pub(crate) mod send_signal;
pub(crate) mod shutdown;
pub(crate) mod start_process;
pub(crate) mod stop_process;
pub(crate) mod style;
pub(crate) mod surface;
