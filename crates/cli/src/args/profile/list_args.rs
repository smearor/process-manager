//! `ListProfilesArgs` - `profile list` arguments.

use process_manager_client::model::ApplicationKey;

/// `profile list <application>` - lists the profiles stored under
/// the application's profile directory.
#[derive(Debug, clap::Args)]
pub struct ListProfilesArgs {
    /// The application whose profiles are listed (a managed app's
    /// label).
    pub application: ApplicationKey,
}
