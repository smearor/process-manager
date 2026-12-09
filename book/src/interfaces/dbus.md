# D-Bus

Session-local access without HTTP or tokens —
`io.smearor.ProcessManager1` at `/io/smearor/ProcessManager` on the
session bus. `--dbus [NAME]` picks the well-known name so a second
daemon instance can coexist.

## Methods

| Method | Signature | Maps to |
|--------|-----------|---------|
| `StartProcess` | `(s label, s config_json) → t` | `ControlCommand::Start` — `config_json` deserializes into `StartProcessArgs` |
| `StartApplication` | `(s label, s desktop_file, s config_json) → t` | resolves the `.desktop` entry daemon-side (path, desktop-file id or display name), `config_json` deserializes into `StartApplicationArgs` |
| `StopProcess` | `(t id) → ()` | `Stop` — signals, waits, escalates to `SIGKILL` |
| `StopLabel` | `(s label) → ()` | `StopLabel` |
| `RestartProcess` | `(t id) → t` | `Restart` — returns the new `ProcessId` |
| `RestartLabel` | `(s label) → at` | `RestartLabel` — the new `ProcessId`s |
| `SendSignal` | `(t id, s signal) → ()` | `SendSignal` — emits `ProcessSignalSent` |
| `SendSignalLabel` | `(s label, s signal) → ()` | `SendSignalLabel` — one signal per process |
| `SetRotation` | `(t id, d degrees) → ()` | `SetRotation` — updates the live rotation, emits `ProcessRotationChanged` |
| `SetRotationLabel` | `(s label, d degrees) → at` | `SetRotationLabel` — all processes under the label |
| `ReportRotation` | `(t id, d degrees) → ()` | same engine op as `SetRotation`, semantically the child reporting its actual orientation (e.g. user gesture) — last-writer-wins on the managed value |
| `GetRotation` | `(t id) → v` | the current managed rotation as `d` degrees — `None` variant when unset |
| `ListProcesses` | `() → s` | JSON `Vec<ProcessInfo>` — no DTO |
| `ListApplications` | `() → s` | JSON `Vec<DesktopApplication>` — the daemon host's `.desktop` entries (GraphQL `applications` counterpart) |
| `Shutdown` | `() → ()` | `ControlCommand::Shutdown` — daemon stops all and exits |

Domain rejections surface as `org.freedesktop.DBus.Error.Failed` with
the `ProcessManagerError` text.

## Signals

`ProcessSpawned`, `ProcessRunning`, `ProcessStopped`,
`ProcessCrashed`, `ProcessRestarted`, `ProcessFailed`,
`ProcessSignalSent`, `ProcessHealthCheckFailed` — each carrying a
`ProcessEventData` struct `(tusssaiaias)`.
`ProcessRotationChanged(data, d degrees)` carries the new rotation as
a second argument — `ProcessEventData`'s signature stays stable.
Broadcast drops emit the synthetic `ProcessLagged(t skipped)` —
re-read `ListProcesses`.

## Wire conventions

- Primitives cross typed: `ProcessId` = `t`, `Label`/`Signal`/
  `ProcessState` = `s` (enum variants serialize their wire names),
  rotation = `d` degrees — `Rotation` deliberately has no `zbus::Type`
  (enum variants with different payloads share no signature), so
  degrees cross raw and `Rotation::from_degrees` re-quantizes at the
  receiver (`90` → `QuarterTurn(Deg90)`, `91.5` → `Free`).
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
