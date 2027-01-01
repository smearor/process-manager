//! GraphQL interface for the process-manager daemon.
//!
//! [`build_schema`] wires [`QueryRoot`]/[`MutationRoot`]/[`SubscriptionRoot`]
//! around the runtime's [`EngineHandle`]; [`serve`] exposes the schema over
//! axum - `POST /graphql` for queries and mutations (Bearer-token guarded),
//! `GET /graphql` upgrades to `graphql-transport-ws` for subscriptions
//! (`connection_init` payload auth), `GET /` serves GraphiQL.
//!
//! The checked-in `schema.graphql` is the wire contract; regenerate it via
//! `cargo run -p process-manager-graphql --bin export_schema` - a snapshot
//! test in [`serve`] keeps code and document in sync.

mod api;
mod error;
mod graphql_interface;
mod schema;
mod serve;

pub use api::EventFilter;
pub use api::ProcessEvent;
pub use error::GraphqlError;
pub use graphql_interface::GraphqlInterface;
pub use process_manager_runtime::InterfaceAuth;
pub use schema::MutationRoot;
pub use schema::QueryRoot;
pub use schema::SubscriptionRoot;
pub use serve::build_schema;
pub use serve::serve;

/// The assembled engine schema type - shared by [`serve`], the
/// `export-schema` binary and tests.
pub type EngineSchema = async_graphql::Schema<QueryRoot, MutationRoot, SubscriptionRoot>;
