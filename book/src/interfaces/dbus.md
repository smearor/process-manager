# D-Bus

Session-local access without HTTP or tokens —
`io.smearor.ProcessManager1` at `/io/smearor/ProcessManager` on the
session bus. `--dbus [NAME]` picks the well-known name so a second
daemon instance can coexist.

## Methods

| Method | Signature | Maps to |
|--------|-----------|---------|
| `StartProcess` | `(s label, s config_json) → t` | `ControlCommand::Start` — `config_json` deserializes into `StartProcessArgs` |
| `StopProcess` | `(t id) → ()` | `Stop` — signals, waits, escalates to `SIGKILL` |
| `StopLabel` | `(s label) → ()` | `StopLabel` |
| `RestartProcess` | `(t id) → t` | `Restart` — returns the new `ProcessId` |
| `RestartLabel` | `(s label) → at` | `RestartLabel` — the new `ProcessId`s |
| `SendSignal` | `(t id, s signal) → ()` | `SendSignal` — emits `ProcessSignalSent` |
| `SendSignalLabel` | `(s label, s signal) → ()` | `SendSignalLabel` — one signal per process |
| `ListProcesses` | `() → s` | JSON `Vec<ProcessInfo>` — no DTO |
| `ListApplications` | `() → s` | JSON `Vec<DesktopApplication>` — the daemon host's `.desktop` entries (GraphQL `applications` counterpart) |
| `Shutdown` | `() → ()` | `ControlCommand::Shutdown` — daemon stops all and exits |

Domain rejections surface as `org.freedesktop.DBus.Error.Failed` with
the `ProcessManagerError` text.

## Signals

`ProcessSpawned`, `ProcessRunning`, `ProcessStopped`,
`ProcessCrashed`, `ProcessRestarted`, `ProcessFailed`,
`ProcessSignalSent`, `ProcessHealthCheckFailed` — each carrying a
`ProcessEventData` struct `(tusssaiaias)`. Broadcast drops emit the
synthetic `ProcessLagged(t skipped)` — re-read `ListProcesses`.

## Wire conventions

- Primitives cross typed: `ProcessId` = `t`, `Label`/`Signal`/
  `ProcessState` = `s` (enum variants serialize their wire names).
- Complex payloads travel as JSON strings — `StartProcessArgs` in,
  `ProcessInfo[]` out — because they can't be D-Bus structs.
- No token: the session bus already enforces the same-UID boundary;
  `remote_mutation` (documented HTTP-only) does not apply.

```bash
busctl --user introspect io.smearor.ProcessManager /io/smearor/ProcessManager
busctl --user call io.smearor.ProcessManager /io/smearor/ProcessManager \
    io.smearor.ProcessManager1 StartProcess ss "smoke" '{"command":"sleep","args":["60"]}'
busctl --user monitor io.smearor.ProcessManager   # watch Process* signals
```
