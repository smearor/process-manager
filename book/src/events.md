# Events & Subscriptions

Every lifecycle transition broadcasts a `DomainEvent` on the runtime
hub; every interface projects it onto its transport. Clients that need
live state subscribe instead of polling.

## Shape

```rust,ignore
pub struct DomainEvent {
    pub kind: EventKind,
    pub data: ProcessEventData,
}
```

`ProcessEventData` carries the process's fields at event time (`id`,
`pid`, `label`, `programName`, `state`, `exitCode`/`exitSignal`,
`restartCount`, …) — enough to render a row without a follow-up query.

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
| `HEALTH_CHECK_FAILED` | a health check tripped |
| `LAGGED` | **synthetic** — the broadcast receiver dropped `n` events |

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
