use crate::cli::ServiceAction;
use clap::Subcommand;

/// Top-level subcommands of `process-managerd`.
#[derive(Subcommand)]
pub enum Commands {
    /// Manage the systemd user service.
    Service {
        /// The service action to perform.
        #[command(subcommand)]
        action: ServiceAction,
    },
}
