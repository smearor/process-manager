//! Selection fragments and decode targets for the wire shapes.
//!
//! The `QueryFragment` structs are selection markers only - cynic
//! derives the document from them and checks every field against
//! `schema.graphql` at compile time; the response decodes through the
//! model types' `Deserialize` (their serde names match the schema's
//! camelCase fields). `pid` is `i32` in the fragments because GraphQL
//! `Int` is signed - the model's `u32` decodes the same JSON number.

mod contract_instance_fields;
mod contract_instance_wire;
mod contracts_fields;
mod contracts_wire;
mod desktop_application_fields;
mod presentation_contract_fields;
mod presentation_contract_wire;
mod process_event_data_fields;
mod process_event_fields;
mod process_event_wire;
mod process_fields;
mod process_metrics_fields;
mod process_wire;
mod rect_int_fields;
mod rotation_contract_fields;
mod rotation_contract_wire;
mod style_contract_fields;
mod style_contract_wire;
mod surface_contract_fields;
mod surface_contract_wire;
mod vec2_int_fields;

pub(crate) use contract_instance_fields::ContractInstanceFields;
pub(crate) use contract_instance_wire::ContractInstanceWire;
pub(crate) use contracts_fields::ContractsFields;
pub(crate) use contracts_wire::ContractsWire;
pub(crate) use desktop_application_fields::DesktopApplicationFields;
pub(crate) use presentation_contract_fields::PresentationContractFields;
pub(crate) use presentation_contract_wire::PresentationContractWire;
pub(crate) use process_event_data_fields::ProcessEventDataFields;
pub(crate) use process_event_fields::ProcessEventFields;
pub(crate) use process_event_wire::ProcessEventWire;
pub(crate) use process_fields::ProcessFields;
pub(crate) use process_metrics_fields::ProcessMetricsFields;
pub(crate) use process_wire::ProcessWire;
pub(crate) use rect_int_fields::RectIntFields;
pub(crate) use rotation_contract_fields::RotationContractFields;
pub(crate) use rotation_contract_wire::RotationContractWire;
pub(crate) use style_contract_fields::StyleContractFields;
pub(crate) use style_contract_wire::StyleContractWire;
pub(crate) use surface_contract_fields::SurfaceContractFields;
pub(crate) use surface_contract_wire::SurfaceContractWire;
pub(crate) use vec2_int_fields::Vec2IntFields;
