//! `.desktop` entry discovery - the XDG applications directories,
//! parsed into spawnable [`DesktopApplication`]s.

use std::collections::HashSet;
use std::path::Path;
use std::path::PathBuf;

use freedesktop_entry_parser::Entry;
use process_manager_model::DesktopApplication;

/// Scans the XDG applications directories for `.desktop` files and
/// returns the launchable entries sorted by (case-insensitive) name.
///
/// Hidden and `NoDisplay` entries are skipped; `Exec` field codes
/// (`%f`, `%u`, `%i`, ...) are stripped so `command` + `args` form a
/// spawnable command line. Duplicated paths (symlinked directory
/// overlap) collapse on first sight.
pub fn scan() -> Vec<DesktopApplication> {
    let mut seen = HashSet::new();
    let mut applications = Vec::new();
    for directory in search_directories() {
        let Ok(entries) = std::fs::read_dir(&directory) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|ext| ext == "desktop")
                && seen.insert(path.clone())
                && let Some(application) = parse_entry(&path)
            {
                applications.push(application);
            }
        }
    }
    applications.sort_by_key(|candidate| candidate.name.to_lowercase());
    applications
}

/// XDG applications directories - system dirs, flatpak/snap exports
/// and the user dirs.
fn search_directories() -> Vec<PathBuf> {
    let mut directories = vec![
        PathBuf::from("/usr/share/applications"),
        PathBuf::from("/usr/local/share/applications"),
        PathBuf::from("/var/lib/flatpak/exports/share/applications"),
        PathBuf::from("/var/lib/snapd/desktop/applications"),
    ];
    if let Some(data_dir) = dirs::data_dir() {
        directories.push(data_dir.join("applications"));
        directories.push(data_dir.join("flatpak/exports/share/applications"));
    }
    if let Some(local_dir) = dirs::data_local_dir() {
        directories.push(local_dir.join("applications"));
    }
    directories
}

/// Parses one `.desktop` file into a [`DesktopApplication`] - `None`
/// for non-`Application` types, hidden/`NoDisplay` entries or entries
/// without a usable `Exec`.
fn parse_entry(path: &Path) -> Option<DesktopApplication> {
    let entry = Entry::parse_file(path).ok()?;
    let first = |attr: &str| entry.get("Desktop Entry", attr).and_then(|values| values.first().cloned());
    if first("Type").is_some_and(|kind| kind != "Application") || first("Hidden").as_deref() == Some("true") || first("NoDisplay").as_deref() == Some("true") {
        return None;
    }
    let mut parts = exec_parts(&first("Exec")?);
    let command = (!parts.is_empty()).then(|| parts.remove(0))?;
    Some(DesktopApplication {
        name: first("Name").or_else(|| path.file_stem().map(|stem| stem.to_string_lossy().into_owned()))?,
        command,
        args: parts,
        icon: first("Icon"),
    })
}

/// Splits an `Exec` line into words, dropping field-code placeholders
/// (`%f`, `%u`, `%i`, `%%` becomes a literal `%`).
fn exec_parts(exec: &str) -> Vec<String> {
    exec.split_whitespace()
        .filter_map(|word| {
            if word.starts_with('%') && word.len() >= 2 {
                (word == "%%").then(|| "%".to_string())
            } else {
                Some(word.to_string())
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exec_parts_strips_field_codes() {
        assert_eq!(exec_parts("firefox %u"), vec!["firefox"]);
        assert_eq!(exec_parts("env VAR=1 flatpak run org.app %f %%"), vec!["env", "VAR=1", "flatpak", "run", "org.app", "%"]);
        assert_eq!(exec_parts("app --icon %i"), vec!["app", "--icon"]);
    }

    #[test]
    fn parse_entry_yields_application() {
        let dir = std::env::temp_dir().join("pm-applications-test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test-app.desktop");
        std::fs::write(&path, "[Desktop Entry]\nType=Application\nName=Test App\nExec=test-app --flag %u\nIcon=test-icon\n").unwrap();
        let application = parse_entry(&path).unwrap();
        assert_eq!(application.name, "Test App");
        assert_eq!(application.command, "test-app");
        assert_eq!(application.args, vec!["--flag"]);
        assert_eq!(application.icon.as_deref(), Some("test-icon"));
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn parse_entry_skips_no_display() {
        let dir = std::env::temp_dir().join("pm-applications-test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("hidden-app.desktop");
        std::fs::write(&path, "[Desktop Entry]\nType=Application\nName=Hidden\nExec=hidden\nNoDisplay=true\n").unwrap();
        assert!(parse_entry(&path).is_none());
        std::fs::remove_file(&path).ok();
    }
}
