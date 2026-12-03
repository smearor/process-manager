use serde::Deserialize;
use serde::Serialize;

/// Mutation policy for the daemon's HTTP interfaces.
///
/// Controls which remote clients may start, stop, restart and signal
/// processes via GraphQL and MCP. Read from `security.remote_mutation`
/// in `daemon.toml`; D-Bus is unaffected (session-bus scoped).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RemoteMutationPolicy {
    /// HTTP interfaces are read-only - process control only via D-Bus.
    Off,

    /// Mutations require the bearer token from
    /// `$XDG_RUNTIME_DIR/process-manager/auth.token`.
    #[default]
    Token,

    /// Mutations require the bearer token and `startProcess` is
    /// restricted to allow-listed commands.
    Allowlist,
}
