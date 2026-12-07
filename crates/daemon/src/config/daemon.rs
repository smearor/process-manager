use crate::config::InterfacesConfig;
use crate::config::LimitsConfig;
use crate::config::SecurityConfig;
use crate::error::DaemonError;
use serde::Deserialize;
use serde::Serialize;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use tracing::info;

/// Daemon configuration, loaded from
/// `$XDG_CONFIG_HOME/process-manager/daemon.toml`.
///
/// Every section is optional - absent sections and fields fall back to
/// their defaults. CLI flags override individual values after loading.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct DaemonConfig {
    /// Interface ports.
    pub interfaces: InterfacesConfig,

    /// Resource limits.
    pub limits: LimitsConfig,

    /// Security and authentication options.
    pub security: SecurityConfig,
}

impl DaemonConfig {
    /// Loads the config from `explicit` (a `--config` value) or
    /// `default_path` (the conventional XDG config file).
    ///
    /// A missing file at the default path yields defaults; a missing
    /// explicitly-requested file is an error. Parse errors always fail -
    /// a malformed config must surface instead of silently defaulting.
    pub fn load(explicit: Option<&Path>, default_path: Option<PathBuf>) -> Result<Self, DaemonError> {
        match explicit {
            Some(path) => Self::read(path),
            None => match default_path {
                Some(path) if path.exists() => Self::read(&path),
                _ => Ok(Self::default()),
            },
        }
    }

    /// Reads and parses a config file.
    fn read(path: &Path) -> Result<Self, DaemonError> {
        let contents = fs::read_to_string(path).map_err(|source| match source.kind() {
            std::io::ErrorKind::NotFound => DaemonError::ConfigNotFound(path.to_path_buf()),
            _ => DaemonError::ConfigRead {
                path: path.to_path_buf(),
                source,
            },
        })?;
        let config: Self = toml::from_str(&contents).map_err(|source| DaemonError::ConfigParse {
            path: path.to_path_buf(),
            source,
        })?;
        info!("config loaded: {}", path.display());
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use process_manager_runtime::RemoteMutationPolicy;

    #[test]
    fn defaults_match_spec() {
        let config = DaemonConfig::default();
        assert_eq!(config.interfaces.graphql_listen, "127.0.0.1:7080".parse::<std::net::SocketAddr>().unwrap());
        assert_eq!(config.interfaces.mcp_listen, "127.0.0.1:7090".parse::<std::net::SocketAddr>().unwrap());
        assert_eq!(config.limits.max_processes, None);
        assert_eq!(config.security.remote_mutation, RemoteMutationPolicy::Token);
    }

    #[test]
    fn parses_partial_toml() {
        let config: DaemonConfig = toml::from_str(
            r#"
[interfaces]
graphql_listen = "0.0.0.0:8080"
mcp_allowed_hosts = ["192.168.178.81", "smearor.local:7090"]

[limits]
max_processes = 5

[security]
remote_mutation = "off"
"#,
        )
        .unwrap();
        assert_eq!(config.interfaces.graphql_listen, "0.0.0.0:8080".parse::<std::net::SocketAddr>().unwrap());
        assert_eq!(config.interfaces.mcp_listen, "127.0.0.1:7090".parse::<std::net::SocketAddr>().unwrap());
        assert_eq!(config.interfaces.mcp_allowed_hosts, vec!["192.168.178.81".to_string(), "smearor.local:7090".to_string()]);
        assert_eq!(config.limits.max_processes, Some(5));
        assert_eq!(config.security.remote_mutation, RemoteMutationPolicy::Off);
    }

    #[test]
    fn missing_explicit_path_is_an_error() {
        let result = DaemonConfig::load(Some(Path::new("/nonexistent/daemon.toml")), None);
        assert!(matches!(result, Err(DaemonError::ConfigNotFound(_))));
    }
}
