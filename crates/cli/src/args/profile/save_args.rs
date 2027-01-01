//! `SaveProfileArgs` - `profile save` arguments.

use process_manager_client::model::ProfileName;

/// `profile save <id> <name>` - captures the process's desired
/// `io.smearor.*` config sections under its label's profile
/// directory.
#[derive(Debug, clap::Args)]
pub struct SaveProfileArgs {
    /// The process whose contract state is captured.
    pub id: u64,
    /// The profile's name (no `/`, no leading `.`, at most 64 chars).
    pub name: ProfileName,
}
