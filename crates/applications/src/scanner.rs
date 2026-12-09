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

/// Resolves `desktop_file` to a [`DesktopApplication`] - accepts a
/// filesystem path (parsed directly, the launcher's stored form) or a
/// desktop-file id/display name matched against the scanned inventory.
/// `None` when the entry does not exist or is not launchable.
pub fn find(desktop_file: &str) -> Option<DesktopApplication> {
    let path = PathBuf::from(desktop_file);
    if path.extension().is_some_and(|ext| ext == "desktop")
        && let Some(application) = parse_entry(&path)
    {
        return Some(application);
    }
    scan()
        .into_iter()
        .find(|application| application.id == desktop_file || application.name == desktop_file)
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
    let name = first("Name").or_else(|| path.file_stem().map(|stem| stem.to_string_lossy().into_owned()))?;
    let icon = first("Icon");
    let mut parts = exec_parts(&first("Exec")?, Some(&name), icon.as_deref(), path);
    let command = (!parts.is_empty()).then(|| parts.remove(0))?;
    Some(DesktopApplication {
        id: path.file_stem().map(|stem| stem.to_string_lossy().into_owned()).unwrap_or_default(),
        path: path.to_string_lossy().into_owned(),
        name,
        command,
        args: parts,
        icon,
        generic_name: first("GenericName"),
        comment: first("Comment"),
        keywords: entry.get("Desktop Entry", "Keywords").map(Vec::from).unwrap_or_default(),
        categories: entry.get("Desktop Entry", "Categories").map(Vec::from).unwrap_or_default(),
    })
}

/// Splits an `Exec` line into argv, resolving the desktop-entry field
/// codes so the result is spawnable without file/URL arguments
/// (freedesktop `Exec` key spec):
///
/// - `%%` becomes a literal `%`
/// - `%f`, `%F`, `%u`, `%U` and the deprecated `%d`, `%D`, `%n`, `%N`,
///   `%v`, `%m` are removed - also when embedded (`--flag=%f` ->
///   `--flag=`); the launcher never opens documents or URLs
/// - `%i` expands to `--icon <Icon>` (two arguments) as a standalone
///   word, to the bare icon path when embedded; dropped without an `Icon` key
/// - `%c` expands to the entry's `Name`, `%k` to the `.desktop` path
/// - unknown field codes are dropped
///
/// Words are tokenized with double-quote awareness - `Exec=sh -c "a %f"`
/// keeps `a ` as one argument and still expands `%f` inside quotes.
fn exec_parts(exec: &str, name: Option<&str>, icon: Option<&str>, desktop_file: &Path) -> Vec<String> {
    split_exec_words(exec)
        .into_iter()
        .flat_map(|word| expand_field_codes(&word, name, icon, desktop_file))
        .filter(|word| !word.is_empty())
        .collect()
}

/// Tokenizes an `Exec` line on unquoted whitespace. Double quotes group
/// words containing spaces; `\x` escapes the next character in- and
/// outside quotes (also used for literal `%` in some entries).
fn split_exec_words(exec: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut quoted = false;
    let mut in_word = false;
    let mut chars = exec.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                if let Some(next) = chars.next() {
                    word.push(next);
                    in_word = true;
                }
            }
            '"' => {
                quoted = !quoted;
                in_word = true;
            }
            c if c.is_whitespace() && !quoted => {
                if in_word {
                    words.push(std::mem::take(&mut word));
                    in_word = false;
                }
            }
            _ => {
                word.push(c);
                in_word = true;
            }
        }
    }
    if in_word {
        words.push(word);
    }
    words
}

/// Expands the field codes inside a single word; a word yields zero,
/// one or two argv entries (`%i` expands to `--icon <icon>`).
fn expand_field_codes(word: &str, name: Option<&str>, icon: Option<&str>, desktop_file: &Path) -> Vec<String> {
    if word == "%i" {
        return icon.map(|icon| vec!["--icon".to_string(), icon.to_string()]).unwrap_or_default();
    }
    let mut expanded = String::new();
    let mut chars = word.chars();
    while let Some(c) = chars.next() {
        if c != '%' {
            expanded.push(c);
            continue;
        }
        match chars.next() {
            Some('%') => expanded.push('%'),
            Some('f' | 'F' | 'u' | 'U' | 'd' | 'D' | 'n' | 'N' | 'v' | 'm') | None => {}
            Some('i') => {
                if let Some(icon) = icon {
                    expanded.push_str(icon);
                }
            }
            Some('c') => {
                if let Some(name) = name {
                    expanded.push_str(name);
                }
            }
            Some('k') => expanded.push_str(&desktop_file.to_string_lossy()),
            Some(_) => {}
        }
    }
    vec![expanded]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parts(exec: &str) -> Vec<String> {
        exec_parts(exec, Some("Test App"), Some("test-icon"), Path::new("/usr/share/applications/test.desktop"))
    }

    #[test]
    fn exec_parts_strips_field_codes() {
        assert_eq!(parts("firefox %u"), vec!["firefox"]);
        assert_eq!(parts("env VAR=1 flatpak run org.app %f %%"), vec!["env", "VAR=1", "flatpak", "run", "org.app", "%"]);
        assert_eq!(parts("app %i"), vec!["app", "--icon", "test-icon"]);
    }

    #[test]
    fn exec_parts_strips_embedded_field_codes() {
        // FIX_SANITIZER: field codes may appear anywhere inside a word.
        assert_eq!(parts("stellarium --startup-script=%f"), vec!["stellarium", "--startup-script="]);
        assert_eq!(parts("app --url=%U --x"), vec!["app", "--url=", "--x"]);
        assert_eq!(parts("app foo%ubar"), vec!["app", "foobar"]);
        assert_eq!(parts("app 100%%"), vec!["app", "100%"]);
        assert_eq!(parts("app %%f"), vec!["app", "%f"]);
    }

    #[test]
    fn exec_parts_expands_context_codes() {
        assert_eq!(parts("app --title=%c"), vec!["app", "--title=Test App"]);
        assert_eq!(parts("app --file=%k"), vec!["app", "--file=/usr/share/applications/test.desktop"]);
        assert_eq!(parts("app --icon=%i"), vec!["app", "--icon=test-icon"]);
    }

    #[test]
    fn exec_parts_respects_quotes() {
        assert_eq!(parts(r#"sh -c "echo %f""#), vec!["sh", "-c", "echo "]);
        assert_eq!(parts(r#"app "two words" --x"#), vec!["app", "two words", "--x"]);
    }

    #[test]
    fn exec_parts_drops_codes_without_context() {
        // No Icon/Name keys available - codes expand to nothing.
        let bare = exec_parts("app %i %c", None, None, Path::new("/a.desktop"));
        assert_eq!(bare, vec!["app"]);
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
