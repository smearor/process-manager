# process-manager-cli

[![Rust Edition](https://img.shields.io/badge/rust-2024-f5b700.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[![License](https://img.shields.io/badge/license-MIT-89fc00.svg)](LICENSE.md)

Scriptable command-line client for the process-manager daemon — every
GraphQL operation as a subcommand, on `process-manager-client`.

```bash
process-manager-cli [--endpoint http://host:7080/graphql] [--json] <command>
```

## Global options

| Option | Effect |
|--------|--------|
| `--endpoint <URL>` | The daemon's GraphQL endpoint — resolution order: flag > `PROCESS_MANAGER_ENDPOINT` > `client.toml` > `http://127.0.0.1:7080/graphql` |
| `--json` | Emit payloads as the model's camelCase serde shape instead of tables/lines (`events` prints NDJSON) |

The auth token resolves automatically: `client.toml`'s `token`, then
the daemon's `$XDG_RUNTIME_DIR/process-manager/auth.token` file.

## Command reference

### Process commands

| Command | Maps to | Purpose |
|---------|---------|---------|
| `list` | `processes` | every managed process as a table (ID/PID/Label/Program/State/Uptime/Restarts) |
| `show <id \| --label L>` | `process` | one process's fields + config JSON |
| `start [OPTIONS] -- <COMMAND> [ARGS...]` | `startProcess` | spawn — prints the bare id |
| `stop <id \| --label L>` | `stopProcess`/`stopLabel` | terminate (signals, waits, escalates) |
| `restart <id \| --label L>` | `restartProcess`/`restartLabel` | respawn — prints the new id |
| `signal <SIGNAL> <id \| --label L>` | `sendSignal`/`sendSignalLabel` | deliver a signal (`signal SIGTERM 3`, mirroring `kill -s`) |
| `events [--kind K]... [--label L]` | `processEvents` | follow the live event stream until Ctrl+C |
| `shutdown` | `shutdown` | remote daemon shutdown |

#### `start` options

| Flag | Effect |
|------|--------|
| `--label <L>` | Process label (default: the command's base name); groups processes for `stop --label`/`events --label` |
| `--namespace <NS>` | Label namespace — registered as `"<namespace>:<label>"` |
| `--env <KEY=VALUE>` | Environment variable for the child (repeatable) |
| `--cwd <DIR>` | Working directory for the child |
| `--shell` | Spawn through the system shell |
| `--forked` | Double-fork so the process outlives the manager (daemon mode) |
| `--terminate-on-exit` | Terminate the process when the owning consumer exits |
| `--kill-signal <SIGNAL>` | Signal for graceful termination |
| `--terminate-timeout-ms <MS>` | Grace period before escalating to `SIGKILL` |
| `--restart` | Restart the process automatically when it exits |
| `--stdin/--stdout/--stderr <CFG>` | Stdio wiring: `NULL`, `INHERIT` or `PIPED` |
| `--rotation <DEGREES>` | View orientation — injected as `IO_SMEAROR_ROTATION_ROTATION`, kept across restarts |
| `--rotation-arg <FLAG>` | Child flag accepting the rotation — appended as `<flag> <degrees>` to the argv |

### Selectors

Exactly-one-of process selector:

| Shape | Used by |
|-------|---------|
| positional `<id>` **or** `--label <L>` | `show`, `stop`, `restart`, `signal` |
| `--id <ID>` **or** `--label <L>` | every contract setter (`rotation`, `style`, `surface` subcommands) |

### `rotation <SUBCOMMAND>` — `io.smearor.Rotation1`

| Subcommand | Value | Sets |
|------------|-------|------|
| `set-rotation <SEL> <DEGREES>` | snapped to 90° steps | `rotation` |
| `set-fill <SEL> <BOOL>` | `true`\|`false` | `fill` |
| `set-fill-strategy <SEL> <fit\|cover\|clamp>` | | `fillStrategy` |
| `set-natural-child-size <SEL> <BOOL>` | | `naturalChildSize` |
| `set-measure-rotated-bounds <SEL> <BOOL>` | | `measureRotatedBounds` |
| `set-gesture-rotation <SEL> <BOOL>` | | `gestureRotation` |
| `set-animations <SEL> <BOOL>` | | `animations` |
| `set-animation-speed-ms <SEL> <MS>` | | `animationSpeedMs` |
| `set-animation-overshoot <SEL> <FACTOR>` | | `animationOvershoot` |
| `set-animation-zoom <SEL> <FACTOR>` | | `animationZoom` |
| `set-animation-kind <SEL> <rotation\|rotation-zoom>` | | `animationKind` |
| `set-input-region <SEL> <BOOL>` | | `inputRegion` |
| `report <id> <PROPERTY=VALUE>...` | actual-state batch | `report_rotation` |

### `style <SUBCOMMAND>` — `io.smearor.Style1`

| Subcommand | Value | Sets |
|------------|-------|------|
| `set-color-scheme <SEL> <SCHEME>` | `default`\|`prefer-light`\|`prefer-dark`\|`force-light`\|`force-dark` | `colorScheme` |
| `set-theme-name <SEL> <NAME>` | GTK theme name | `themeName` |
| `set-named-colors <SEL> <NAME=COLOR>...` | e.g. `accent=#dc0073` | `namedColors` |
| `report <id> <PROPERTY=VALUE>...` | actual-state batch | `report_style` |

### `surface <SUBCOMMAND>` — `io.smearor.Surface1`

| Subcommand | Value | Sets |
|------------|-------|------|
| `set-background <SEL> <COLOR> <OPACITY>` | surface backdrop | `background` |
| `set-child-background <SEL> <COLOR> <OPACITY>` | child backdrop | `childBackground` |
| `set-click-through <SEL> <BOOL>` | pointer events pass through | `clickThrough` |
| `set-animations <SEL> <BOOL>` | | `animations` |
| `set-animation-speed-ms <SEL> <MS>` | | `animationSpeedMs` |
| `set-animation-easing <SEL> <linear\|ease-in\|ease-out\|ease-in-out>` | | `animationEasing` |
| `report <id> <PROPERTY=VALUE>...` | actual-state batch | `report_surface` |

The `report` subcommands send the process's *actual* contract state as
desired-state entries (no live apply). Keys are camelCase property
names; values parse as JSON first, then as plain strings:

```bash
process-manager-cli rotation report 3 fill=false animationSpeedMs=250
process-manager-cli style report 3 'namedColors={"accent":"#dc0073"}'
```

### `shell-completions <ACTION> <SHELL>`

Generates shell completion scripts from the clap command tree via
`clap_complete` — the one subcommand that needs no daemon connection.

| Command | Effect |
|---------|--------|
| `shell-completions print <SHELL>` | Writes the script to stdout (`bash`, `zsh`, `fish`, `elvish`, `powershell`) |
| `shell-completions install <SHELL>` | Writes it to the shell's conventional location |

Install targets on Linux:

| Shell | Destination |
|-------|-------------|
| `bash` | `/usr/share/bash-completion/completions/process-manager-cli` |
| `zsh` | `/usr/share/zsh/functions/Completion/Base/_process-manager-cli` |
| `fish` | XDG config dir: `fish/completions/process-manager-cli.fish` |

The Debian package ships pre-generated bash, zsh and fish scripts;
`tools/update-debian-package.sh` regenerates them from a release
build before `cargo deb` runs.

## Value reference

| Type | Accepted values |
|------|-----------------|
| `SIGNAL` / `--kill-signal` | `SIGTERM`, `SIGKILL`, `SIGHUP`, `SIGUSR_1`, ... — case-insensitive, underscores optional |
| `--stdin`/`--stdout`/`--stderr` | `NULL`, `INHERIT`, `PIPED` (case-insensitive) |
| `--kind` (events) | `SPAWNED`, `RUNNING`, `STOPPED`, `CRASHED`, `RESTARTED`, `FAILED`, `SIGNAL_SENT`, `ROTATION_CHANGED`, `STYLE_CHANGED`, `SURFACE_CHANGED`, `PRESENTATION_CHANGED`, `HEALTH_CHECK_FAILED`, `METRICS`, `LAGGED` |
| Contract enums | kebab-case serde names (`cover`, `rotation-zoom`, `force-dark`, `ease-in-out`) — `_` counts as `-` |
| `<BOOL>` setters | `true`/`false`, `yes`/`no`, `on`/`off`, `1`/`0` |

## Exit codes

- `0` — success (`start` prints just the id for `id=$(...)` capture)
- `!= 0` — GraphQL `errors` (printed via `miette` including
  `extensions.code`) **or** a domain `false` result (`stop` on a dead
  process, empty restart)

## Examples

```sh
process-manager-cli list                                  # process table
process-manager-cli start --label web -- cargo dev        # spawn, prints the id
process-manager-cli show 1                                # details
process-manager-cli events --kind spawned --kind stopped  # follow events
process-manager-cli signal SIGUSR_1 1                     # send signal
process-manager-cli restart 1                             # respawn
process-manager-cli stop --label web                      # stop a group
process-manager-cli rotation set-rotation --id 1 90       # rotate a tabletop app
process-manager-cli shutdown                              # stop the daemon
```

`process-manager-cli --help` lists the full surface; each subcommand
has its own `--help`.

## License

MIT
