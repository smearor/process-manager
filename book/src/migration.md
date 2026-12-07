# Migration Guide

How existing consumers move from ad-hoc process tracking to the
process manager — two roles, two paths.

## Shared consumers (daemon-backed)

Consumers that only *use* managed processes (launch, stop, observe)
talk to the daemon. Pick the interface that fits the consumer:

| Consumer | Suggested surface | Why |
|----------|-------------------|-----|
| `smearor-swipe-launcher` | **D-Bus** (or GraphQL via `process-manager-client`) | session-local, no token; launcher already scans `.desktop` Execs — they map 1:1 to `StartProcessArgs` |
| `wallpaper-engine-rs` | **D-Bus** | starts `mpvpaper`/`photo-book`/`video-book` under own labels — `StartProcess(label, config_json)` |
| scripts / other session tools | **D-Bus** (`busctl`) | zero deps |
| external / scripted clients | **GraphQL** via `process-manager-cli` | `--json` output, label selectors |
| agents | **MCP** | tools + `processmanager://` resources |

### Migration steps (shared)

1. Replace the private spawn/tracking code with
   `StartProcess(label, config)` — keep your own label (`"wallpaper"`,
   `"launcher"`, …) so `stop_label`/`restart_label` address your group.
2. Replace `/proc` polling with the event stream (`processEvents`
   subscription or `Process*` D-Bus signals); on `LAGGED` re-read the
   snapshot.
3. Keep `terminate_on_exit` semantics in mind: the daemon's shutdown
   stops managed processes — a session logout takes them down, which
   matches the old per-app lifetime.
4. Drop `TrackedProcess`/wait-threads — the daemon owns reaping,
   escalation (`SIGTERM` → timeout → `SIGKILL`) and restart policies.

### Config mapping

| Old field (ad-hoc) | `StartProcessArgs` / `ProcessConfig` |
|--------------------|-------------------------------------|
| argv | `command` + `args` |
| env vars | `env` map |
| cwd | `working_dir` |
| `nohup`/`setsid` detach | `forked` |
| kill via `kill(pid, SIGTERM)` | `stopProcess` — escalation built in |
| auto-restart loop | `restart_on_exit` + `restart_trigger` + `restart_policy` |

## Embedded consumer (`smearor-wrot-standalone`)

`smearor-wrot-standalone` embeds `process-manager-engine` directly —
no daemon, no wire:

```toml
[dependencies]
process-manager-engine = { path = "crates/engine" }
```

- Build a `ProcessConfig` via `TypedBuilder` (same API as before —
  the old `process-manager` import surface is preserved through
  engine re-exports).
- `ProcessManager::new()` or `with_reaper(interval, sender)` — the
  reaper emits `ProcessExitEvent`s; optionally drive
  `EngineRuntime::with_reaper` for the channelized hub
  (`broadcast`/`watch`/`mpsc`) instead.
- `process-manager-socket` supplies the `Socket`/`SocketManager`
  plumbing for `WAYLAND_DISPLAY` injection — it stays a standalone
  crate.

## Notable API changes vs the old library

| Before | Now |
|--------|-----|
| `process-manager` monolith | split: `process-manager-model` + `process-manager-engine` (+ `-socket`) |
| `terminate_timeout_ms`, `dependency_timeout_ms` | `terminate_timeout`, `dependency_timeout` as `std::time::Duration` (serde still integer ms) |
| `ProcessExitEvent` polled via `try_recv` | reaper channel **and** `DomainEvent` broadcast on the runtime hub |
| `snapshot.processes` | `snapshot.state` (`DaemonSnapshot`) |
| bare `u64` ids/counters | `ProcessId`, `SpawnSequence`, `SpawnedAt` newtypes |
