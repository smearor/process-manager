use serde::Deserialize;
use serde::Serialize;

/// A launchable desktop application discovered on the daemon's host -
/// one `Type=Application` `.desktop` entry, reduced to what a remote
/// client needs to offer `startProcess` for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::SimpleObject))]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
#[must_use]
pub struct DesktopApplication {
    /// The desktop file's stem (e.g. `"firefox"`) - the identifier
    /// `StartApplication` resolves; `#[serde(default)]` keeps older
    /// daemons' `list_applications` responses decodable.
    #[serde(default)]
    pub id: String,

    /// Display name from the desktop entry's `Name` key (file stem as
    /// fallback).
    pub name: String,

    /// Program to spawn - `argv[0]` of the `Exec` line.
    pub command: String,

    /// Arguments from `Exec` with field codes (`%f`, `%u`, `%i`, ...)
    /// stripped, so `command` + `args` form a spawnable command line.
    pub args: Vec<String>,

    /// Themed icon name from the `Icon` key, when declared.
    pub icon: Option<String>,
}
