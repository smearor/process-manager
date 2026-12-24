# Events & Subscriptions

Every lifecycle transition broadcasts a `DomainEvent` on the runtime
hub; every interface projects it onto its transport. Clients that need
live state subscribe instead of polling.

## Shape

```rust,ignore
pub enum DomainEvent {
    Spawned(ProcessEventData),
    Running(ProcessEventData),
    // … one variant per lifecycle transition …
    RotationChanged { data: ProcessEventData, rotation: Rotation },
    HealthCheckFailed(ProcessEventData),
}
```

`ProcessEventData` carries the process's fields at event time (`id`,
`pid`, `label`, `programName`, `state`, `exitCode`/`exitSignal`,
`restartCount`, …) — enough to render a row without a follow-up query.
`RotationChanged` is the one variant with extra payload: the new
`rotation` travels alongside the usual `data` context.

## `EventKind`

| Kind | Fired when |
|------|-----------|
| `SPAWNED` | a process entry was created (spawn or dependency placeholder) |
| `RUNNING` | the child is alive and in `RUNNING` state |
| `STOPPED` | clean exit or escalation landed |
| `CRASHED` | unexpected non-zero/signal exit |
| `EXITED` | the reaper observed the wait status |
| `RESTARTED` | a respawn went out under an existing id |
| `DEPENDENCY_WAITING` | the entry parks until a dependency resolves |
| `DEPENDENCY_TIMEOUT` | the wait timed out |
| `SIGNAL_SENT` | a `sendSignal` landed |
| `ROTATION_CHANGED` | a `setRotation`/`reportRotation` landed — carries the new `rotation` |
| `HEALTH_CHECK_FAILED` | a health check tripped |
| `LAGGED` | **synthetic** — the broadcast receiver dropped `n` events |

## Rotation events

`setRotation`/`reportRotation` don't replace the process — they mutate
live view state, so `ROTATION_CHANGED` projects with the new value
attached:

- **GraphQL**: `ProcessEvent.rotation` (typed `Rotation`, null on
  other kinds) on the `processEvents` stream.
- **D-Bus**: a dedicated `ProcessRotationChanged(data, d degrees)`
  signal — `ProcessEventData`'s `(tusssaiaias)` signature stays
  stable, degrees cross as `f64`.
- **Clients**: `ProcessEvent::Domain { kind: ROTATION_CHANGED, .. }`
  — the client's `ProcessEvent` does not project the value yet; re-read
  `processes()` for the new `rotation` (as with any event, the snapshot
  is authoritative).

The running child picks the value up from the event; the next
incarnation additionally gets `IO_SMEAROR_ROTATION_ROTATION` injected at
spawn — the rotation survives `restart`/`restart_on_exit` ([Rotation
in ProcessConfig](engine/config.md)).

## `LAGGED` semantics

`broadcast` is bounded — a slow subscriber can miss events. Instead of
silently dropping, the receiver surfaces `Lagged(dropped)`:

- **GraphQL**: a `ProcessEvent` with `kind: LAGGED`, `skipped: n` and
  `data: null` (the model's interface-facing variant — it never comes
  from the engine itself).
- **D-Bus**: a synthetic `ProcessLagged(skipped)` signal.
- **Clients**: `ProcessEvent::Lagged { skipped }` from
  `events()`/`event_stream()`.

The correct reaction is always the same: **re-read the snapshot**.
Any event — real or `LAGGED` — means the table may have changed;
query `processes` for consistency, don't chase per-event deltas.

## Subscription ordering note

`graphql-transport-ws` has no per-operation ack: a mutation issued
immediately after `subscribe` can still win the race against the
server-side registration. `process-manager-client` narrows that window
to a scheduling tick by resolving `subscribe` only after the frame is
written to the socket — for a guaranteed-empty window, issue a query
first.
