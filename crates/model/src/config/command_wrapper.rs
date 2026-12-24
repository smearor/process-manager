//! `CommandWrapper` - an argv prefix wrapped around a spawned
//! application's own argv (e.g. `smearor-wrot`).

use serde::Deserialize;
use serde::Serialize;

/// A command wrapped around another argv - when set on
/// [`StartApplicationArgs`](crate::StartApplicationArgs), the daemon
/// spawns `wrapper.command <wrapper.args> <entry.command> <entry.args>
/// <client args>`: the desktop entry's argv becomes the wrapper's inner
/// command.
///
/// Wrapper-specific flags (e.g. `smearor-wrot`'s `--rotation`/`--speed`)
/// belong in [`Self::args`] - the consumer knows its wrapper's CLI
/// contract. The managed `rotation` attribute travels independently via
/// the `IO_SMEAROR_ROTATION_ROTATION` environment variable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::InputObject))]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
pub struct CommandWrapper {
    /// The wrapper executable (PATH-resolved or absolute).
    pub command: String,
    /// The wrapper's own arguments - followed by the wrapped argv.
    #[serde(default)]
    pub args: Vec<String>,
}
