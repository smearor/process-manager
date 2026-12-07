//! Client-side configuration file -
//! `~/.config/process-manager/client.toml`.

use std::path::PathBuf;

use serde::Deserialize;
use smearor_commons_xdg::AppDirs;

/// Contents of the client config file - one shared file for `cli`,
/// `gtk` and every other consumer (the daemon's own config lives
/// separately in `daemon.toml`).
#[derive(Debug, Default, Deserialize)]
pub struct ClientConfig {
    /// Daemon endpoint (`http://host:port/graphql`).
    pub endpoint: Option<String>,
    /// Explicit Bearer token - normally unnecessary: the token file
    /// the daemon writes to `$XDG_RUNTIME_DIR` is read automatically.
    /// Useful for a daemon on another host.
    pub token: Option<String>,
}

impl ClientConfig {
    /// `~/.config/process-manager/client.toml` - `XDG_CONFIG_HOME`
    /// aware; `None` when no config base resolves.
    pub fn config_path() -> Option<PathBuf> {
        AppDirs::new("process-manager").config_file("client.toml")
    }

    /// Loads the config from [`ClientConfig::config_path`]; `None` when
    /// the file is absent or unreadable.
    pub fn load() -> Option<Self> {
        let path = Self::config_path()?;
        let text = std::fs::read_to_string(path).ok()?;
        toml::from_str(&text).ok()
    }
}
