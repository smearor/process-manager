//! cynic schema bindings for the GraphQL client - `use_schema!`
//! generates the `schema` module (type markers plus the
//! `variable::Variable` trait) from the checked-in SDL.
//!
//! The impls below tie the model types to their schema counterparts
//! without the codegen derives owning serde - serde already uses the
//! schema's vocabulary (`SCREAMING_SNAKE_CASE` enums, camelCase
//! `StartProcessArgs`), so `impl_scalar!` and hand-written
//! [`cynic::Enum`]/`Variable` impls are enough and no conditional
//! serde impl can diverge under feature unification.

/// Schema types generated from `crates/graphql/schema.graphql` -
/// every `#[cynic(schema_module = ...)]` derive resolves against it
/// (re-exported as `crate::schema`, cynic's default lookup path).
pub mod schema {
    cynic::use_schema!("../graphql/schema.graphql");
}

cynic::impl_scalar!(crate::ApplicationKey, schema::ApplicationKey);
cynic::impl_scalar!(crate::BusName, schema::BusName);
cynic::impl_scalar!(crate::ContractProfile, schema::JSON);
cynic::impl_scalar!(crate::ExitCode, schema::ExitCode);
cynic::impl_scalar!(crate::ExitSignal, schema::ExitSignal);
cynic::impl_scalar!(crate::InstanceId, schema::InstanceSegment);
cynic::impl_scalar!(crate::Label, schema::Label);
cynic::impl_scalar!(crate::ProcessConfig, schema::JSON);
cynic::impl_scalar!(crate::ProcessId, schema::ProcessId);
cynic::impl_scalar!(crate::ProfileName, schema::ProfileName);
cynic::impl_scalar!(crate::SpawnSequence, schema::SpawnSequence);
cynic::impl_scalar!(crate::SpawnedAt, schema::SpawnedAt);

/// Ties a model enum to its schema enum marker - the derive's serde
/// impls are deliberately not generated; serde already emits the
/// schema's variant names.
macro_rules! impl_graphql_enum {
    ($type:ty, $marker:ty, $name:literal) => {
        impl cynic::Enum for $type {
            type SchemaType = $marker;
        }

        cynic::impl_coercions!($type, $marker);

        impl schema::variable::Variable for $type {
            const TYPE: cynic::variables::VariableType = cynic::variables::VariableType::Named($name);
        }
    };
}

impl_graphql_enum!(crate::EventKind, schema::EventKind, "EventKind");
impl_graphql_enum!(crate::KillSignal, schema::KillSignal, "KillSignal");
impl_graphql_enum!(crate::ProcessState, schema::ProcessState, "ProcessState");
impl_graphql_enum!(crate::Signal, schema::Signal, "Signal");
impl_graphql_enum!(crate::SmearorInterface, schema::SmearorInterface, "SmearorInterface");
impl_graphql_enum!(crate::StdioConfig, schema::StdioConfig, "StdioConfig");

// `startProcess` takes a `ProcessConfigInput!` - `StartProcessArgs`
// serializes to exactly that document (camelCase field names are the
// schema's), so coercion and `Variable` impls are the only binding
// needed.
cynic::impl_coercions!(crate::StartProcessArgs, schema::ProcessConfigInput);

impl schema::variable::Variable for crate::StartProcessArgs {
    const TYPE: cynic::variables::VariableType = cynic::variables::VariableType::Named("ProcessConfigInput");
}
