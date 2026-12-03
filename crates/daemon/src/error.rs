use process_manager_engine::ProcessManagerError;
use std::io;
use std::path::PathBuf;
use thiserror::Error;

/// Error type of the `process-managerd` daemon.
#[derive(Debug, Error)]
pub enum DaemonError {
    /// The config file exists but could not be read.
    #[error("failed to read config file {path}: {source}")]
    ConfigRead {
        /// The config file path.
        path: PathBuf,
        /// The underlying I/O error.
        source: io::Error,
    },

    /// The config file could not be parsed as TOML.
    #[error("failed to parse config file {path}: {source}")]
    ConfigParse {
        /// The config file path.
        path: PathBuf,
        /// The TOML parse error.
        source: toml::de::Error,
    },

    /// The explicitly requested config file does not exist.
    #[error("config file not found: {0}")]
    ConfigNotFound(PathBuf),

    /// The engine failed to start.
    #[error("engine error: {0}")]
    Engine(#[from] ProcessManagerError),
}
