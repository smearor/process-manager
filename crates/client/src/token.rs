//! The Bearer token as a NewType - explicit flag, `client.toml` or
//! the daemon's `$XDG_RUNTIME_DIR` token file resolve into it.

use std::fmt::Display;
use std::fmt::Formatter;

use smearor_commons_xdg::AppDirs;

use crate::ClientConfig;

/// Bearer token for the daemon's HTTP interfaces.
///
/// Resolution order for [`ClientToken::resolve`]: an explicit value
/// (flag/env) wins, else `client.toml`'s `token`, else the
/// `auth.token` file the daemon writes to
/// `$XDG_RUNTIME_DIR/process-manager/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientToken(String);

impl ClientToken {
    /// Wraps a raw token value.
    pub fn new(token: impl Into<String>) -> Self {
        Self(token.into())
    }

    /// Resolves the effective token: `explicit` wins, then
    /// `client.toml`'s `token`, then the daemon's token file. `None`
    /// when no source yields one - the client then talks
    /// unauthenticated (works against `security.auth.enabled = false`).
    pub fn resolve(explicit: Option<String>) -> Option<Self> {
        explicit
            .or_else(|| ClientConfig::load().and_then(|c| c.token))
            .map(Self::new)
            .or_else(Self::from_token_file)
    }

    /// Reads `$XDG_RUNTIME_DIR/process-manager/auth.token` - the file
    /// the daemon generates on startup (mode `0600`, tmpfs-backed).
    fn from_token_file() -> Option<Self> {
        let path = AppDirs::new("process-manager").runtime_file("auth.token")?;
        let token = std::fs::read_to_string(path).ok()?;
        Some(Self(token.trim().to_owned()))
    }

    /// The raw token value - the `Authorization: Bearer` header and
    /// the WS `connection_init` `authToken` payload.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Redacted - tokens must not leak into logs.
impl Display for ClientToken {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("<redacted>")
    }
}
