//! Known programs for the start dialog - `Type=Application` `.desktop`
//! entries scanned from the XDG applications directories, plus the
//! daemon's `security.allowed_commands` allowlist.

use std::collections::HashSet;
use std::path::PathBuf;

use freedesktop_entry_parser::Entry;

/// A launchable program offered by the start dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownProgram {
    /// Display name (desktop `Name` or the bare allowed command).
    pub name: String,
    /// Program to spawn (`argv[0]`).
    pub command: String,
    /// Pre-filled arguments (desktop `Exec` minus field codes).
    pub args: Vec<String>,
    /// Themed icon name (desktop entries only).
    pub icon: Option<String>,
    /// Also listed in the daemon's `allowed_commands` allowlist.
    pub allowlisted: bool,
}

/// Scans the XDG applications directories for `.desktop` files and
/// returns the launchable entries sorted by name.
///
/// Hidden and `NoDisplay` entries are skipped; `Exec` field codes
/// (`%f`, `%u`, `%i`, ...) are stripped so the result is a spawnable
/// command line.
pub fn scan_desktop_entries() -> Vec<KnownProgram> {
    let mut seen = HashSet::new();
    let mut programs = Vec::new();
    for directory in search_directories() {
        let Ok(entries) = std::fs::read_dir(&directory) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|ext| ext == "desktop")
                && seen.insert(path.clone())
                && let Some(program) = parse_entry(&path)
            {
                programs.push(program);
            }
        }
    }
    programs.sort_by_key(|a| a.name.to_lowercase());
    programs
}

/// Folds the daemon's `allowed_commands` into `programs` - commands
/// already covered by a desktop entry get flagged `allowlisted`, the
/// rest appear as bare-command rows so the dialog offers everything
/// the daemon will actually accept under `remote_mutation = allowlist`.
pub fn merge_allowed_commands(programs: &mut Vec<KnownProgram>, allowed: &[String]) {
    for command in allowed {
        if let Some(program) = programs.iter_mut().find(|program| program.command == *command) {
            program.allowlisted = true;
        } else {
            programs.push(KnownProgram {
                name: command.clone(),
                command: command.clone(),
                args: Vec::new(),
                icon: None,
                allowlisted: true,
            });
        }
    }
    programs.sort_by_key(|a| a.name.to_lowercase());
}

/// XDG applications directories - same search list the app-launcher
/// service uses (system dirs, flatpak/snap exports, user dirs).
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

/// Parses one `.desktop` file into a [`KnownProgram`] - `None` for
/// non-`Application` types, hidden/`NoDisplay` entries or entries
/// without a usable `Exec`.
fn parse_entry(path: &PathBuf) -> Option<KnownProgram> {
    let entry = Entry::parse_file(path).ok()?;
    let first = |attr: &str| entry.get("Desktop Entry", attr).and_then(|values| values.first().cloned());
    if first("Type").is_some_and(|kind| kind != "Application") || first("Hidden").as_deref() == Some("true") || first("NoDisplay").as_deref() == Some("true") {
        return None;
    }
    let mut parts = exec_parts(&first("Exec")?);
    let command = (!parts.is_empty()).then(|| parts.remove(0))?;
    Some(KnownProgram {
        name: first("Name").or_else(|| path.file_stem().map(|stem| stem.to_string_lossy().into_owned()))?,
        command,
        args: parts,
        icon: first("Icon"),
        allowlisted: false,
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
    fn merge_flags_matches_and_appends_missing() {
        let mut programs = vec![KnownProgram {
            name: "Firefox".into(),
            command: "firefox".into(),
            args: vec![],
            icon: None,
            allowlisted: false,
        }];
        merge_allowed_commands(&mut programs, &["firefox".to_string(), "custom-tool".to_string()]);
        assert!(programs.iter().find(|p| p.command == "firefox").unwrap().allowlisted);
        let custom = programs.iter().find(|p| p.command == "custom-tool").unwrap();
        assert!(custom.allowlisted);
        assert_eq!(programs.len(), 2);
    }
}
