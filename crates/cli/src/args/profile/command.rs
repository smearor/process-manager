//! `ProfileCommand` - the `profile` subcommand dispatch.

use clap::Subcommand;

use crate::args::profile::ApplyProfileArgs;
use crate::args::profile::DeleteProfileArgs;
use crate::args::profile::ListProfilesArgs;
use crate::args::profile::SaveProfileArgs;

/// Contract-profile save/apply/list/delete operations.
#[derive(Debug, Subcommand)]
pub enum ProfileCommand {
    /// Capture a process's desired contract state as a named profile.
    Save(SaveProfileArgs),
    /// Apply a stored profile to every process under a label.
    Apply(ApplyProfileArgs),
    /// List the profiles stored under an application.
    List(ListProfilesArgs),
    /// Delete a stored profile.
    Delete(DeleteProfileArgs),
}
