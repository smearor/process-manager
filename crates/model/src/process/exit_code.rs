use serde::Deserialize;
use serde::Serialize;
use std::fmt;

/// Exit code of a terminated process.
///
/// Raw value from `ExitStatus::code()` - `0` means a clean exit. Kept as
/// `i32` since process exit codes have no cross-platform enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
#[must_use]
pub struct ExitCode(i32);

impl ExitCode {
    /// Creates an exit code from a raw value.
    pub fn new(value: i32) -> Self {
        Self(value)
    }

    /// The raw exit code value.
    pub fn raw(self) -> i32 {
        self.0
    }

    /// Whether the process exited successfully (code `0`).
    pub fn is_success(self) -> bool {
        self.0 == 0
    }
}

impl From<i32> for ExitCode {
    fn from(value: i32) -> Self {
        Self(value)
    }
}

impl fmt::Display for ExitCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(feature = "async-graphql")]
async_graphql::scalar!(ExitCode);

/// `ExitCode` crosses the D-Bus wire as a bare `i32` (`i`) - the
/// newtype is wire-transparent.
#[cfg(feature = "zbus")]
impl zbus::Type for ExitCode {
    const SIGNATURE: &'static zbus::Signature = <i32 as zbus::Type>::SIGNATURE;
}
