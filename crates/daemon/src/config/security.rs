use process_manager_runtime::RemoteMutationPolicy;
use serde::Deserialize;
use serde::Serialize;

/// Security and authentication options.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SecurityConfig {
    /// Mutation policy for the HTTP interfaces (`off`, `token`,
    /// `allowlist`).
    pub remote_mutation: RemoteMutationPolicy,
}
