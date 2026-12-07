use process_manager_runtime::RemoteMutationPolicy;
use serde::Deserialize;
use serde::Serialize;
use std::collections::HashSet;

/// Security and authentication options.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SecurityConfig {
    /// Mutation policy for the HTTP interfaces (`off`, `token`,
    /// `allowlist`).
    pub remote_mutation: RemoteMutationPolicy,

    /// Commands `startProcess` may spawn under the `allowlist` policy -
    /// the daemon's strongest privilege (arbitrary spawning) is narrowed
    /// to a positive list even if the session token leaks.
    pub allowed_commands: HashSet<String>,

    /// Authentication options for the HTTP/WS interfaces.
    pub auth: AuthConfig,
}

/// Token authentication options for the GraphQL/MCP HTTP interfaces.
///
/// When enabled (the default), an ephemeral 256-bit token is generated
/// at startup, written to `$XDG_RUNTIME_DIR/process-manager/auth.token`
/// (mode `0600`) and required as `Authorization: Bearer` on HTTP and as
/// `authToken` in the `connection_init` payload on subscriptions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AuthConfig {
    /// Whether interfaces require the session token. Disabling leaves
    /// the `127.0.0.1` bind as the only boundary - same-user processes
    /// stay unsandboxed anyway, so this mainly relaxes for tooling.
    pub enabled: bool,
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self { enabled: true }
    }
}
