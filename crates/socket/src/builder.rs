use crate::error::SocketBuilderError;
use crate::socket::Socket;
use std::path::PathBuf;

/// Builds Wayland socket paths within `XDG_RUNTIME_DIR`.
///
/// Either validates a user-provided socket name ([`build_named`]) or
/// generates a unique one by incrementing a counter until a free name
/// is found ([`build_unique`]).
///
/// [`build_named`]: SocketBuilder::build_named
/// [`build_unique`]: SocketBuilder::build_unique
#[must_use]
pub struct SocketBuilder;

impl SocketBuilder {
    /// Build a `Socket` from an explicit socket name.
    ///
    /// Validates that no socket with that name already exists in
    /// `XDG_RUNTIME_DIR`.
    pub fn build_named(socket_name: &str) -> Result<Socket, SocketBuilderError> {
        Self::check_socket_exists(socket_name)?;
        Self::build_socket_path(socket_name)
    }

    /// Build a `Socket` with a generated unique name.
    ///
    /// Generates a name from the given base name by incrementing a
    /// counter (`<base_name>-0`, `<base_name>-1`, ...) until a free
    /// name is found.
    pub fn build_unique(base_name: &str) -> Result<Socket, SocketBuilderError> {
        let socket_name = Self::generate_unique_socket_name(base_name)?;
        Self::build_socket_path(&socket_name)
    }

    /// Check if a socket exists and return an error if it does.
    pub fn check_socket_exists(socket_name: &str) -> Result<(), SocketBuilderError> {
        let runtime_dir = std::env::var("XDG_RUNTIME_DIR").map_err(|_| SocketBuilderError::XdgRuntimeDirNotSet)?;
        let socket_path = PathBuf::from(runtime_dir).join(socket_name);
        if socket_path.exists() {
            return Err(SocketBuilderError::SocketAlreadyExists);
        }
        Ok(())
    }

    /// Generate a unique socket name by incrementing the number at the end.
    pub fn generate_unique_socket_name(base_name: &str) -> Result<String, SocketBuilderError> {
        let runtime_dir = std::env::var("XDG_RUNTIME_DIR").map_err(|_| SocketBuilderError::XdgRuntimeDirNotSet)?;
        let mut counter = 0;
        let mut socket_name = format!("{}-{}", base_name, counter);
        loop {
            let socket_path = PathBuf::from(&runtime_dir).join(&socket_name);
            if !socket_path.exists() {
                return Ok(socket_name);
            }
            counter += 1;
            socket_name = format!("{}-{}", base_name, counter);
            if counter > 10000 {
                return Err(SocketBuilderError::GenerateUniqueSocketNameFailed);
            }
        }
    }

    /// Build the full socket path from a relative name in `XDG_RUNTIME_DIR`.
    pub fn build_socket_path(socket_name: &str) -> Result<Socket, SocketBuilderError> {
        Ok(PathBuf::from(std::env::var("XDG_RUNTIME_DIR").map_err(|_| SocketBuilderError::XdgRuntimeDirNotSet)?)
            .join(socket_name)
            .into())
    }
}
