use clap::Subcommand;

/// Lifecycle actions for the `process-managerd` user service.
#[derive(Subcommand)]
pub enum ServiceAction {
    /// Write the unit file under `systemd/user/` and enable it.
    Install {
        /// Start the service right after enabling.
        #[arg(long)]
        now: bool,
    },
    /// Disable and remove the unit file.
    Uninstall,
}
