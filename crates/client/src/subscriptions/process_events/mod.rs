//! `processEvents` subscription - the domain-event stream, built via
//! cynic.

pub(crate) mod api;
pub(crate) mod query;
pub(crate) mod sub;

pub use query::ProcessEventsFilter;
