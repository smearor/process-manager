use serde::Deserialize;
use serde::Serialize;
use std::fmt;

/// Raw signal number that terminated a process.
///
/// Value from `ExitStatus::signal()` - deliberately not [`crate::signal::Signal`],
/// which only covers the signals the manager can send; a process can die
/// from any signal (`SIGSEGV`, `SIGPIPE`, ...).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
#[must_use]
pub struct ExitSignal(i32);

impl ExitSignal {
    /// Creates an exit signal from a raw signal number.
    pub fn new(value: i32) -> Self {
        Self(value)
    }

    /// The raw signal number.
    pub fn raw(self) -> i32 {
        self.0
    }
}

impl From<i32> for ExitSignal {
    fn from(value: i32) -> Self {
        Self(value)
    }
}

impl fmt::Display for ExitSignal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(feature = "async-graphql")]
async_graphql::scalar!(ExitSignal);

/// `ExitSignal` crosses the D-Bus wire as a bare `i32` (`i`) - the
/// newtype is wire-transparent.
#[cfg(feature = "zbus")]
impl zbus::Type for ExitSignal {
    const SIGNATURE: &'static zbus::Signature = <i32 as zbus::Type>::SIGNATURE;
}
