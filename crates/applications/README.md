# process-manager-applications

[![Rust Edition](https://img.shields.io/badge/rust-2024-f5b700.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[![License](https://img.shields.io/badge/license-MIT-89fc00.svg)](LICENSE.md)

XDG desktop-application discovery for the process-manager daemon.

## Overview

`scan()` walks the applications directories (system dirs, flatpak/snap
exports, user dirs) and returns `Type=Application` `.desktop` entries
as `DesktopApplication` records — `id`, canonical `path`, `name`,
spawnable `command` + `args` (Exec field codes stripped), `icon` and
the `GenericName`/`Comment`/`Keywords`/`Categories` metadata, sorted by
name. `Hidden`/`NoDisplay` entries are skipped.

The daemon serves this over the GraphQL `applications` query and the
MCP `processmanager://applications` resource so remote clients can
offer the **daemon host's** programs for `startProcess` — a client-side
scan would list the wrong machine's applications on a remote endpoint.

## Usage

```rust
let applications = process_manager_applications::scan();
for app in applications {
    println!("{} → {} {:?}", app.name, app.command, app.args);
}
```

## License

MIT
