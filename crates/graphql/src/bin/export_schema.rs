//! Prints the engine schema's SDL to stdout - the wire contract for
//! codegen, docs and client-side document validation:
//!
//! ```sh
//! cargo run -p process-manager-graphql --bin export_schema > schema.graphql
//! ```

use process_manager_graphql::EngineSchema;
use process_manager_graphql::MutationRoot;
use process_manager_graphql::QueryRoot;
use process_manager_graphql::SubscriptionRoot;

/// Entry point - builds the schema (no `EngineHandle` needed, only
/// resolvers consume it) and prints its SDL.
fn main() {
    let schema = EngineSchema::build(QueryRoot, MutationRoot, SubscriptionRoot).finish();
    println!("{}", schema.sdl());
}
