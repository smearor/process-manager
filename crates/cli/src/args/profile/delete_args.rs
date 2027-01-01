//! `DeleteProfileArgs` - `profile delete` arguments.

use process_manager_client::model::ApplicationKey;
use process_manager_client::model::ProfileName;

/// `profile delete <application> <name>` - removes the stored
/// profile.
#[derive(Debug, clap::Args)]
pub struct DeleteProfileArgs {
    /// The application whose profile is deleted (a managed app's
    /// label).
    pub application: ApplicationKey,
    /// The profile's name.
    pub name: ProfileName,
}
