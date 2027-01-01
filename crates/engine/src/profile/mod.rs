//! Contract-profile persistence - the [`ContractProfileStore`] lays
//! [`ContractProfile`] files out under
//! `$XDG_CONFIG_HOME/process-manager/profiles/<application>/<name>.json`
//! and merges them into [`ProcessConfig`] at spawn.
//!
//! [`ContractProfile`]: process_manager_model::ContractProfile
//! [`ProcessConfig`]: process_manager_model::ProcessConfig

mod error;
mod store;

pub use error::ProfileStoreError;
pub use store::ContractProfileStore;
