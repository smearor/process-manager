# GTK

`process-manager-gtk` is the Adwaita overview app — a remote client
that turns the daemon's process table into a live, actionable window.

```bash
process-manager-gtk
```

Endpoint resolution is the same as the CLI (`PROCESS_MANAGER_ENDPOINT`
> `client.toml` > default).

## The window

- `adw::Application` + `adw::ApplicationWindow` — `ToolbarView` with
  an `adw::HeaderBar` and `adw::WindowTitle` (subtitle = connection
  state).
- A `ColumnView` in a `.card`-styled scrolled window lists every
  managed process: ID, PID, Label, Program, **State** (tinted by
  severity — `.success`/`.warning`/`.error`), **Uptime** and
  **Restarts** — numerics render in tabular figures.
- Action feedback arrives as `adw::Toast`s on a `ToastOverlay`.

## Actions

Header-bar buttons act on the selected row: **Stop** (destructive),
**Restart**, **Send Signal** (a `DropDown` picker for
`SIGTERM`/`SIGINT`/`SIGHUP`/`SIGKILL`/`SIGUSR_1`/`SIGUSR_2` +
send button) and **Refresh** — plus **Start...** which opens the
start dialog.

## The start dialog

An `adw::Dialog` offering three program sources merged into a
searchable `.boxed-list`:

1. **`.desktop` entries** — `Type=Application` files scanned from the
   XDG applications directories (`freedesktop_entry_parser`), field
   codes stripped from `Exec`, `Hidden`/`NoDisplay` skipped.
2. **`security.allowed_commands`** — the daemon's allowlist, fetched
   via `allowedCommands` on every connect and merged in (covered
   entries get flagged, bare commands appear as icon-less rows).
3. **Free-form fields** — `adw::EntryRow`s for Label, Command,
   Arguments and Environment (`KEY=VALUE` pairs); any selection only
   pre-fills, everything stays editable.

Label left empty defaults to the command's file name, like the CLI.

## Internals

- A dedicated tokio thread owns `ProcessManagerClient` + the
  `event_stream()` subscription; `async_channel` bridges into the GTK
  main context (`UiMsg` snapshots / `UiCommand` actions).
- Any domain event (and `LAGGED`) triggers a snapshot re-fetch — no
  per-row delta tracking, always consistent.
- A 1-second tick calls `items_changed(0, n, n)` to rebind uptime
  cells in place.
- Session-reconnect loop (3 s) survives daemon restarts: the
  subscription uses `event_stream()` (fail-fast) rather than the
  internally-reconnecting `events()`, so a dropped daemon ends the
  session — and every retry rebuilds the client, re-resolving the
  `auth.token` file. That is what lets the app attach to a **new**
  daemon instance: a restarted daemon generates a fresh token, which
  the pinned credential of an in-stream reconnect would never pick up.
  Disconnects clear the process list (stale ids/pids) and show in the
  title subtitle; identical failures toast once, not per attempt.
- Fluent i18n per the ecosystem convention
  (`i18n/{en,de}/process-manager-gtk.ftl`).
