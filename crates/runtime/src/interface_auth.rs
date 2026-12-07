use crate::RemoteMutationPolicy;
use crate::policy_error::PolicyError;
use smearor_commons_daemon::AuthToken;
use std::collections::HashSet;

/// Authentication and mutation policy shared by the HTTP interfaces
/// (GraphQL, MCP streamable HTTP).
///
/// `token == None` means `security.auth.enabled = false` - every request
/// passes; the `127.0.0.1` bind remains the only boundary. With a token,
/// requests must present it as `Authorization: Bearer <token>` (plain
/// HTTP) or an equivalent transport payload (WS `connection_init`).
///
/// The D-Bus interface does not use this type - the session bus is
/// already the trust boundary.
#[derive(Clone)]
pub struct InterfaceAuth {
    /// The ephemeral session token clients must present; `None` disables
    /// authentication.
    pub token: Option<AuthToken>,
    /// Mutation policy (`off`, `token`, `allowlist`).
    pub remote_mutation: RemoteMutationPolicy,
    /// Commands permitted by `start_process` under `Allowlist`.
    pub allowed_commands: HashSet<String>,
}

impl InterfaceAuth {
    /// Whether an `Authorization` header value carries
    /// `Bearer <token>` matching the session token. Open access when no
    /// token was configured.
    pub fn accepts_bearer(&self, authorization: Option<&str>) -> bool {
        let Some(token) = &self.token else {
            return true;
        };
        authorization
            .and_then(|value| value.strip_prefix("Bearer "))
            .is_some_and(|given| given == token.as_str())
    }

    /// Whether a raw token value matches the session token - for
    /// transports that carry the credential outside an HTTP header
    /// (e.g. the WS `connection_init` `authToken` field).
    pub fn accepts_token(&self, token: Option<&str>) -> bool {
        let Some(expected) = &self.token else {
            return true;
        };
        token.is_some_and(|given| given == expected.as_str())
    }

    /// Rejects every mutation when `security.remote_mutation = "off"`.
    pub fn check_mutation(&self) -> Result<(), PolicyError> {
        if self.remote_mutation == RemoteMutationPolicy::Off {
            return Err(PolicyError::MutationsDisabled);
        }
        Ok(())
    }

    /// Under `Allowlist`, `start_process` accepts only commands declared
    /// in `security.allowed_commands` - the daemon's strongest privilege
    /// is restricted to a positive list even when the token is known.
    pub fn check_command_allowed(&self, command: &str) -> Result<(), PolicyError> {
        if self.remote_mutation == RemoteMutationPolicy::Allowlist && !self.allowed_commands.contains(command) {
            return Err(PolicyError::CommandNotAllowed(command.to_string()));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn token_auth() -> InterfaceAuth {
        InterfaceAuth {
            token: Some(AuthToken::generate().unwrap()),
            remote_mutation: RemoteMutationPolicy::Token,
            allowed_commands: HashSet::new(),
        }
    }

    #[test]
    fn bearer_acceptance() {
        let auth = token_auth();
        let token = auth.token.as_ref().unwrap().as_str().to_string();
        assert!(!auth.accepts_bearer(None));
        assert!(!auth.accepts_bearer(Some("Bearer wrong")));
        assert!(auth.accepts_bearer(Some(&format!("Bearer {token}"))));
        assert!(auth.accepts_token(Some(&token)));
        assert!(!auth.accepts_token(Some("other")));
    }

    #[test]
    fn open_access_without_token() {
        let auth = InterfaceAuth {
            token: None,
            remote_mutation: RemoteMutationPolicy::Token,
            allowed_commands: HashSet::new(),
        };
        assert!(auth.accepts_bearer(None));
        assert!(auth.accepts_token(None));
    }
}
