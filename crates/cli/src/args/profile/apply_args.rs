//! `ApplyProfileArgs` - `profile apply` arguments.

use process_manager_client::model::ProfileName;

/// `profile apply <label> <name>` - applies the profile stored under
/// `<label>` to every process running under it.
#[derive(Debug, clap::Args)]
pub struct ApplyProfileArgs {
    /// The label selecting both the profile directory and the target
    /// processes.
    pub label: String,
    /// The profile's name.
    pub name: ProfileName,
}
