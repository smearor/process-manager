# CLI

`process-manager-cli` is the scriptable client — every operation on
the daemon, one binary, GraphQL-only.

```bash
process-manager-cli [--endpoint http://host:7080/graphql] [--json] <command>
```

## Global options

| Option | Effect |
|--------|--------|
| `--endpoint <URL>` | The daemon's GraphQL endpoint — resolution order: flag > `PROCESS_MANAGER_ENDPOINT` > `client.toml` > `http://127.0.0.1:7080/graphql` |
| `--json` | Emit payloads as the model's camelCase serde shape instead of tables/lines (`events` prints one JSON document per line — NDJSON) |

The auth token resolves automatically: `client.toml`'s `token`, then
the daemon's `$XDG_RUNTIME_DIR/process-manager/auth.token` file — no
flag needed (unauthenticated access still works when the daemon has
`security.auth.enabled = false`).

## Process commands

### `list`

Every managed process as a table (ID/PID/Label/Program/State/
Uptime/Restarts). Maps to the `processes` query.

### `show <id | --label L>`

One process's fields plus its config JSON. Maps to the `process`
query.

### `start [OPTIONS] -- <COMMAND> [ARGS...]`

Spawns a process under the manager and prints the bare id (for
`id=$(...)` capture). Maps to `startProcess`. The first positional is
the program, everything after goes to the child's argv verbatim —
use `--` to separate flag-looking arguments.

| Flag | Effect |
|------|--------|
| `--label <L>` | Process label (default: the command's base name); groups processes for `stop --label`/`events --label` |
| `--namespace <NS>` | Label namespace — the daemon registers the process as `"<namespace>:<label>"`, isolating the consumer's group |
| `--env <KEY=VALUE>` | Environment variable for the child (repeatable) |
| `--cwd <DIR>` | Working directory for the child |
| `--shell` | Spawn through the system shell |
| `--forked` | Double-fork so the process outlives the manager (daemon mode) |
| `--terminate-on-exit` | Terminate the process when the owning consumer exits |
| `--kill-signal <SIGNAL>` | Signal for graceful termination (`SIGTERM`, `SIGKILL`, ...) |
| `--terminate-timeout-ms <MS>` | Grace period before escalating to `SIGKILL` |
| `--restart` | Restart the process automatically when it exits |
| `--stdin/--stdout/--stderr <CFG>` | Stdio wiring: `NULL`, `INHERIT` or `PIPED` |
| `--rotation <DEGREES>` | View orientation for tabletop applications — injected as `IO_SMEAROR_ROTATION_ROTATION` into the child environment, kept across restarts |
| `--rotation-arg <FLAG>` | Child flag that accepts the rotation (e.g. `--rotation-arg "--rotation"`) — appended as `<flag> <degrees>` to the spawned argv when `--rotation` is also set |

### `stop <id | --label L>`

Terminates the selected process(es) — signals, waits, escalates. Maps
to `stopProcess`/`stopLabel`.

### `restart <id | --label L>`

Respawns the selected process(es), printing the new id. Maps to
`restartProcess`/`restartLabel`.

### `signal <SIGNAL> <id | --label L>`

Delivers a signal — required positionals precede optional ones, so
the signal comes first (`signal SIGTERM 3`, mirroring `kill -s`).
Maps to `sendSignal`/`sendSignalLabel`.

### `events [--kind K]... [--label L]`

Follows the live domain-event stream until Ctrl+C (subscription
`processEvents`, reconnecting).

| Flag | Effect |
|------|--------|
| `--kind <K>` | Only these event kinds (repeatable; schema names like `SPAWNED`, `SIGNAL_SENT`, `HEALTH_CHECK_FAILED` — default: all) |
| `--label <L>` | Only events for processes under this label |

### `shutdown`

Shuts the daemon down remotely (it stops all managed processes
first). Maps to `shutdown`.

## Selectors

Commands that target processes take an exactly-one-of selector:

| Shape | Used by |
|-------|---------|
| positional `<id>` **or** `--label <L>` | `show`, `stop`, `restart`, `signal` |
| `--id <ID>` **or** `--label <L>` | every contract setter (`rotation`, `style`, `surface` subcommands) |

The contract setters use flags because an optional positional `id`
cannot precede a setter's required value positional (clap orders
required positionals first). `report` is the exception: reports are
always per-process, so it takes a plain required `<id>`.

## `rotation <SUBCOMMAND>` — `io.smearor.Rotation1`

| Subcommand | Value | Sets |
|------------|-------|------|
| `set-rotation <SEL> <DEGREES>` | snapped to 90° steps (or a free angle) | `rotation` |
| `set-fill <SEL> <BOOL>` | `true`\|`false` | `fill` |
| `set-fill-strategy <SEL> <STRATEGY>` | `fit`\|`cover`\|`clamp` | `fillStrategy` |
| `set-natural-child-size <SEL> <BOOL>` | measure the child at its natural size | `naturalChildSize` |
| `set-measure-rotated-bounds <SEL> <BOOL>` | report rotated bounds to the layout | `measureRotatedBounds` |
| `set-gesture-rotation <SEL> <BOOL>` | touch rotation gestures | `gestureRotation` |
| `set-animations <SEL> <BOOL>` | animate rotation transitions | `animations` |
| `set-animation-speed-ms <SEL> <MS>` | transition duration | `animationSpeedMs` |
| `set-animation-overshoot <SEL> <FACTOR>` | overshoot of the rotation spring | `animationOvershoot` |
| `set-animation-zoom <SEL> <FACTOR>` | zoom-out scale during transitions | `animationZoom` |
| `set-animation-kind <SEL> <KIND>` | `rotation`\|`rotation-zoom` | `animationKind` |
| `set-input-region <SEL> <BOOL>` | rotate the input region along | `inputRegion` |
| `report <id> <PROPERTY=VALUE>...` | actual-state batch | `report_rotation` |

`<SEL>` is the flag selector `--id`/`--label`.

## `style <SUBCOMMAND>` — `io.smearor.Style1`

| Subcommand | Value | Sets |
|------------|-------|------|
| `set-color-scheme <SEL> <SCHEME>` | `default`\|`prefer-light`\|`prefer-dark`\|`force-light`\|`force-dark` | `colorScheme` |
| `set-theme-name <SEL> <NAME>` | the GTK theme name | `themeName` |
| `set-named-colors <SEL> <NAME=COLOR>...` | e.g. `accent=#dc0073` | `namedColors` |
| `set-stylesheet <SEL> <CSS>` | inline CSS; `''` removes the stylesheet | `stylesheet` |
| `set-style-mode <SEL> <MODE>` | `none`\|`fixed`\|`remember`\|`follow` | `styleMode` |
| `report <id> <PROPERTY=VALUE>...` | actual-state batch | `report_style` |

## `surface <SUBCOMMAND>` — `io.smearor.Surface1`

| Subcommand | Value | Sets |
|------------|-------|------|
| `set-background <SEL> <COLOR> <OPACITY>` | surface backdrop — CSS color + `0.0..=1.0` | `background` |
| `set-child-background <SEL> <COLOR> <OPACITY>` | child backdrop | `childBackground` |
| `set-click-through <SEL> <BOOL>` | pass pointer events through | `clickThrough` |
| `set-animations <SEL> <BOOL>` | animate surface transitions | `animations` |
| `set-animation-speed-ms <SEL> <MS>` | transition duration | `animationSpeedMs` |
| `set-animation-easing <SEL> <EASING>` | `linear`\|`ease-in`\|`ease-out`\|`ease-in-out` | `animationEasing` |
| `report <id> <PROPERTY=VALUE>...` | actual-state batch | `report_surface` |

The `report` subcommands send the process's *actual* contract state
as desired-state entries (the `a{sv}`-equivalent — no live apply).
Keys are camelCase property names; values parse as JSON first, then
as plain strings:

```bash
process-manager-cli rotation report 3 fill=false animationSpeedMs=250
process-manager-cli style report 3 'namedColors={"accent":"#dc0073"}'
```

## `shell-completions <ACTION> <SHELL>`

Generates shell completion scripts straight from the clap command
tree via `clap_complete` — the one subcommand that needs no daemon
connection (`main` dispatches it before the endpoint resolve).

| Action | Effect |
|--------|--------|
| `print <SHELL>` | Writes the script to stdout — `bash`, `zsh`, `fish`, `elvish`, `powershell` |
| `install <SHELL>` | Writes it to the shell's conventional location |

Install targets on Linux:

| Shell | Destination |
|-------|-------------|
| `bash` | `/usr/share/bash-completion/completions/process-manager-cli` |
| `zsh` | `/usr/share/zsh/functions/Completion/Base/_process-manager-cli` |
| `fish` | XDG config dir: `fish/completions/process-manager-cli.fish` |

```bash
process-manager-cli shell-completions print zsh | sudo tee /usr/share/zsh/functions/Completion/Base/_process-manager-cli
```

The Debian package ships pre-generated bash, zsh and fish scripts;
`tools/update-debian-package.sh` regenerates them from a release
build before `cargo deb` runs.

## Value reference

| Type | Accepted values |
|------|-----------------|
| `SIGNAL` / `--kill-signal` | Schema names — `SIGTERM`, `SIGKILL`, `SIGHUP`, `SIGUSR_1`, ... — parsed case-insensitively, underscores optional (`sigusr1`, `signal-sent` spellings work) |
| `--stdin`/`--stdout`/`--stderr` | `NULL`, `INHERIT`, `PIPED` (case-insensitive) |
| `--kind` (events) | `SPAWNED`, `RUNNING`, `STOPPED`, `CRASHED`, `RESTARTED`, `FAILED`, `SIGNAL_SENT`, `ROTATION_CHANGED`, `STYLE_CHANGED`, `SURFACE_CHANGED`, `PRESENTATION_CHANGED`, `HEALTH_CHECK_FAILED`, `METRICS`, `LAGGED` (case-insensitive) |
| Contract enums (`fill-strategy`, `animation-kind`, `color-scheme`, `easing`) | kebab-case serde names — `_` counts as `-` |
| `<BOOL>` setters | clap's boolish values: `true`/`false`, `yes`/`no`, `on`/`off`, `1`/`0` |

## Exit codes

- `0` — success (`start` prints just the id for `id=$(...)`
  capture)
- `!= 0` — GraphQL `errors` (printed via `miette` including
  `extensions.code`) **or** a domain `false` result (`stop` on a
  dead process, empty restart)

## Typical workflows

```bash
# spawn + follow lifecycle
id=$(process-manager-cli start --label web -- cargo dev)
process-manager-cli events --kind spawned --kind stopped &
process-manager-cli show "$id" --json | jq '.[0].state'

# label-scoped control
process-manager-cli restart --label workers
process-manager-cli signal --label workers SIGHUP
```
