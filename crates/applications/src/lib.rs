//! `process-manager-applications` - XDG desktop-application discovery.
//!
//! Scans the applications directories for `Type=Application` `.desktop`
//! entries and returns them as [`DesktopApplication`]s - the daemon's
//! GraphQL `applications` query and MCP `processmanager://applications`
//! resource serve this list so remote clients can offer real programs
//! for `startProcess`.

mod scanner;

pub use scanner::find;
pub use scanner::scan;
