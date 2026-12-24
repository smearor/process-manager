# Desktop Applications

`startApplication` moves `.desktop` handling into the daemon: it
resolves the entry (filesystem path, desktop-file id or display name),
expands the spec's `Exec` field codes (`%f`/`%u`/`%i`/`%c`/… — quoting
aware), and spawns the result like `startProcess` would.

## Surface

| Interface | Call |
|-----------|------|
| GraphQL | `startApplication(label: Label!, desktopFile: String!, input: ApplicationConfigInput!) → ProcessId!` |
| D-Bus | `StartApplication(s label, s desktop_file, s config_json) → t` — `config_json` is `StartApplicationArgs` |
| MCP | `start_application(label, desktop_file, config)` |

`ApplicationConfigInput`/`StartApplicationArgs` is the `startProcess`
surface minus `command`/base `args` — the entry supplies those; client
`args` **append** after the entry's own arguments (e.g. a URL to open).
Everything else is identical: `namespace`, `env`, `forked`,
`terminateOnExit`, `restartOnExit`, `rotation`/`rotationArg`, stdio,
plus `wrapper` below. `allowed_commands` under
`remote_mutation = "allowlist"` checks the **resolved** entry command —
the allowlist can't be bypassed via `.desktop` files.

```graphql
mutation {
  startApplication(
    label: "mail"
    desktopFile: "thunderbird"
    input: { namespace: "launcher", forked: true, args: ["--compose"] }
  )
}
```

## `CommandWrapper`

`input.wrapper: {command, args}` puts an argv prefix around the entry
argv — the daemon composes:

```
wrapper.command <wrapper.args> [<rotation_arg> <deg>] <entry.command> <entry.args> <client args>
```

The inner argv always lands last — wrapper CLIs that take the wrapped
command mid-arguments don't fit (a `--` terminator in `wrapper.args`
does). One wrapper level; the wrapper binary itself is also checked
against `allowed_commands`.

### smearor-wrot — rotatable window

```json
"wrapper": {"command": "smearor-wrot", "args": ["--rotation", "180", "--speed", "1.5"]},
"rotation": {"QuarterTurn": "Deg180"}
```

`Rotation` serializes as the serde enum — snapped `{"QuarterTurn":
"Deg180"}` (also `SixthTurn`/`EighthTurn`) or continuous
`{"Free": <radians>}`.

The wrapper's own flags live in `wrapper.args` (the consumer knows its
wrapper's CLI contract); the managed `rotation` travels independently
via `IO_SMEAROR_ROTATION_ROTATION` and updates live through
`setRotation`/`ROTATION_CHANGED`.

### firejail — sandboxed launch

```json
"wrapper": {"command": "firejail", "args": ["--private", "--net=none"]}
```

→ `firejail --private --net=none <entry argv>`.

### ssh — launch on another host

```json
"wrapper": {"command": "ssh", "args": ["user@table2", "--"]}
```

→ `ssh user@table2 -- <entry argv>` — the entry command executes on the
remote side; the daemon still tracks the local `ssh` process (exit,
signal, restart).

### flatpak-spawn — escape a sandboxed caller

```json
"wrapper": {"command": "flatpak-spawn", "args": ["--host"]}
```

→ `flatpak-spawn --host <entry argv>` — spawns outside the consumer's
sandbox back on the session host.

### env — ad-hoc variable injection

```json
"wrapper": {"command": "env", "args": ["GDK_BACKEND=wayland", "GTK_THEME=Adwaita:dark"]}
```

→ `env GDK_BACKEND=wayland GTK_THEME=Adwaita:dark <entry argv>` —
shorthand when a dedicated `env` map already exists but the wrapper
shape is what's at hand.

## `rotation_arg` placement

Without a wrapper the daemon appends `<rotation_arg> <degrees>` at the
end of argv. **With** a wrapper the flag belongs to the wrapper and is
inserted right after `wrapper.args` — appending at the end would leak
it into the inner application's argv.

## Resolution rules

`desktopFile` accepts three forms:

1. **Path** — `/usr/share/applications/firefox.desktop` (parsed
   directly; what a launcher typically stores)
2. **Desktop-file id** — `firefox` (matched against the scanned
   inventory's `DesktopApplication.id`, the file stem)
3. **Display name** — `Firefox` (matched against `Name=`)

`applications`/`ListApplications`/`processmanager://applications`
return the inventory the daemon resolved from, so clients can offer
exactly the launchable set instead of scanning locally.
