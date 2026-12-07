use thiserror::Error;

/// Rejection of a mutation under `security.remote_mutation`.
///
/// Interface crates map this onto their transport's error shape
/// (GraphQL `extensions.code`, MCP `ErrorData`); the policy itself is
/// transport-agnostic.
#[derive(Debug, Error)]
pub enum PolicyError {
    /// `security.remote_mutation = "off"` - the HTTP interfaces are
    /// read-only; process control is D-Bus-only.
    #[error("mutations are disabled (security.remote_mutation = \"off\")")]
    MutationsDisabled,

    /// Under `Allowlist`, `startProcess` accepts only commands declared
    /// in `security.allowed_commands`.
    #[error("command '{0}' is not in security.allowed_commands")]
    CommandNotAllowed(String),
}
