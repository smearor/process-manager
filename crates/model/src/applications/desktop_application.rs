use serde::Deserialize;
use serde::Serialize;

/// A launchable desktop application discovered on the daemon's host -
/// one `Type=Application` `.desktop` entry carrying the spawn argv
/// plus the search/display metadata (`GenericName`, `Comment`,
/// `Keywords`, `Categories`) a launcher or agent needs to filter and
/// present it.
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

    /// Canonical path of the `.desktop` file on the daemon's host -
    /// clients that parse or reference the file itself need the
    /// location, not just the id.
    #[serde(default)]
    pub path: String,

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

    /// Generic description from the `GenericName` key (e.g. `"Web
    /// Browser"`), when declared.
    #[serde(default)]
    pub generic_name: Option<String>,

    /// Tooltip text from the `Comment` key, when declared.
    #[serde(default)]
    pub comment: Option<String>,

    /// Search terms from the `Keywords` key (already split on `;`).
    #[serde(default)]
    pub keywords: Vec<String>,

    /// Menu categories from the `Categories` key (already split on `;`).
    #[serde(default)]
    pub categories: Vec<String>,
}
