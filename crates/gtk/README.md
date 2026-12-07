# process-manager-gtk

[![Rust Edition](https://img.shields.io/badge/rust-2024-f5b700.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[![License](https://img.shields.io/badge/license-MIT-89fc00.svg)](LICENSE.md)

Adwaita overview app for the process-manager daemon — a live,
actionable process table on `process-manager-client`.

## Features

- `adw::Application` + `ToolbarView`; `ColumnView` card listing ID,
  PID, label, program, state (severity-tinted), uptime, restarts
- Row actions in the header bar: Stop, Restart, Send Signal
  (SIGTERM/SIGINT/SIGHUP/SIGKILL/SIGUSR_1/SIGUSR_2)
- **Start...** dialog with known programs merged from three sources:
  XDG `.desktop` entries, the daemon's `security.allowed_commands`
  allowlist and free-form fields (label/command/args/env)
- Live updates: a tokio thread owns the `events()` subscription and
  pushes snapshots into the GTK main context; session-reconnect loop
  survives daemon restarts; results arrive as `adw::Toast`s
- Fluent i18n (`i18n/{en,de}/process-manager-gtk.ftl`)

## Usage

```sh
process-manager-gtk
```

Endpoint resolution: `PROCESS_MANAGER_ENDPOINT` >
`~/.config/process-manager/client.toml` > default.

## License

MIT
