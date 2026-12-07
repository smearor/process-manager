use std::collections::HashSet;

use axum::http::HeaderMap;
use process_manager_runtime::RemoteMutationPolicy;
use smearor_commons_daemon::AuthToken;

use crate::GraphqlError;
use axum::http::header::AUTHORIZATION;
use serde_json::Value;

/// Authentication and mutation policy for the GraphQL interface.
///
/// `token == None` means `security.auth.enabled = false` - every request
/// passes; the `127.0.0.1` bind remains the only boundary. With a token,
/// `POST /graphql` requires `Authorization: Bearer <token>` and the
/// `graphql-transport-ws` handshake requires `{"authToken": "..."}` in
/// the `connection_init` payload.
#[derive(Clone)]
pub struct InterfaceAuth {
    /// The ephemeral session token clients must present; `None` disables
    /// authentication.
    pub token: Option<AuthToken>,
    /// Mutation policy (`off`, `token`, `allowlist`).
    pub remote_mutation: RemoteMutationPolicy,
    /// Commands permitted by `startProcess` under `Allowlist`.
    pub allowed_commands: HashSet<String>,
}

impl InterfaceAuth {
    /// Whether an HTTP request's `Authorization: Bearer` header matches
    /// the session token. Open access when no token was configured.
    pub fn accepts_http(&self, headers: &HeaderMap) -> bool {
        let Some(token) = &self.token else {
            return true;
        };
        headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "))
            .is_some_and(|given| given == token.as_str())
    }

    /// Whether a `connection_init` payload carries a matching
    /// `authToken` field.
    pub fn accepts_ws(&self, payload: &Value) -> bool {
        let Some(token) = &self.token else {
            return true;
        };
        payload
            .get("authToken")
            .and_then(|value| value.as_str())
            .is_some_and(|given| given == token.as_str())
    }

    /// Rejects every mutation when `security.remote_mutation = "off"`.
    pub fn check_mutation(&self) -> Result<(), GraphqlError> {
        if self.remote_mutation == RemoteMutationPolicy::Off {
            return Err(GraphqlError::MutationsDisabled);
        }
        Ok(())
    }

    /// Under `Allowlist`, `startProcess` accepts only commands declared in
    /// `security.allowed_commands` - the daemon's strongest privilege is
    /// restricted to a positive list even when the token is known.
    pub fn check_command_allowed(&self, command: &str) -> Result<(), GraphqlError> {
        if self.remote_mutation == RemoteMutationPolicy::Allowlist && !self.allowed_commands.contains(command) {
            return Err(GraphqlError::CommandNotAllowed(command.to_string()));
        }
        Ok(())
    }
}
