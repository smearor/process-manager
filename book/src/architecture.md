# Architecture

One engine, one runtime hub, N interfaces, M clients. The daemon owns
the process table; every wire surface and every consumer talks to the
same `EngineHandle` — no interface ever reaches into engine internals.

```mermaid
graph LR
    classDef engine fill: #f5b700, stroke: #333333, stroke-width: 2px, color: #000000
    classDef runtime fill: #00a1e4, stroke: #ffffff, stroke-width: 2px, color: #ffffff
    classDef iface fill: #dc0073, stroke: #ffffff, stroke-width: 2px, color: #ffffff
    classDef client fill: #89fc00, stroke: #333333, stroke-width: 2px, color: #000000
    classDef lib fill: #1e1e1e, stroke: #00a1e4, stroke-width: 2px, color: #ffffff

    Engine["process-manager-engine<br/><small>ProcessManager · reaper · supervision</small>"]:::engine
    Runtime["process-manager-runtime<br/><small>broadcast · watch · mpsc + InterfaceAuth</small>"]:::runtime
    GQL["process-manager-graphql<br/><small>axum · queries/mutations/subscription</small>"]:::iface
    DBus["process-manager-dbus<br/><small>zbus · io.smearor.ProcessManager1</small>"]:::iface
    MCP["process-manager-mcp<br/><small>rmcp · tools + resources</small>"]:::iface
    Client["process-manager-client<br/><small>cynic + ws</small>"]:::client
    CLI["process-manager-cli"]:::client
    GTK["process-manager-gtk"]:::client
    Daemon["process-managerd"]:::lib
    Commons["smearor-commons-daemon<br/><small>RuntimeHub · AuthToken · tracing · shutdown</small>"]:::lib
    Model["process-manager-model"]:::lib

    Daemon --> Engine
    Daemon --> Runtime
    Daemon --> GQL & DBus & MCP
    Engine --> Runtime
    GQL & DBus & MCP --> Runtime
    CLI --> Client
    GTK --> Client
    Client -->|"http + ws"| GQL
    Runtime --> Commons
    Engine & Runtime & Client --> Model
```

## The two data paths

**Commands** (start/stop/restart/signal/shutdown): interface →
`mpsc<ControlCommand>` + oneshot reply → engine. The reply carries the
typed result (`ProcessId`, `bool`, `Vec<ProcessId>`) back to the
interface's caller — the `Confirmed`/`Reply` plumbing lives in
`smearor-commons-daemon`.

**Events** (spawned/running/stopped/crashed/restarted/…): engine →
`broadcast<DomainEvent>` → every subscriber. The GraphQL subscription
streams them over `graphql-transport-ws`, the D-Bus side emits one
signal per `EventKind`, the MCP side fans them into
`notifications/resources/updated`. Drops surface as a synthetic
`LAGGED`/`ProcessLagged` event, never as silent gaps
([Events](events.md)).

**Snapshots**: `watch<EngineSnapshot>` — the current process list with
a monotonically increasing `SnapshotRevision`. Queries read it
lock-free; after any event a client can always re-fetch a consistent
list.

## Crate boundaries

- **`process-manager-model`** — pure data: newtypes, enums, serde
  shapes. The serde representation *is* the GraphQL wire shape, so
  `ProcessInfo`/`ProcessEventData` decode without DTOs. Wire bindings
  (`async-graphql` derive, `cynic` schema, `zbus::Type`,
  `schemars::JsonSchema`) sit behind same-named features.
- **`process-manager-engine`** — owns OS processes: spawn, wait,
  escalate, restart. Knows nothing about interfaces.
- **`process-manager-runtime`** — the hub glue: channels from
  `smearor-commons-daemon`, plus `InterfaceAuth` shared by both HTTP
  surfaces.
- **`process-managerd`** — composition root: config + token + spawn
  everything.
- **Interfaces** — transport only: parse the wire shape, call the
  handle, encode results.
- **Clients** — `process-manager-client` is the only client-side crate
  that knows the wire format; CLI and GTK are pure consumers.

## Auth at a glance

- HTTP surfaces (GraphQL, MCP-HTTP) require `Authorization: Bearer
  <token>`; the WS subscription carries `authToken` in
  `connection_init`. The token is a fresh 256-bit random value per
  daemon start, at `$XDG_RUNTIME_DIR/process-manager/auth.token`.
- `security.remote_mutation` gates *all* mutations (`off` / `token` /
  `allowlist`), regardless of transport.
- D-Bus and MCP-stdio need no token — the session bus and the spawned
  pipe are already same-UID boundaries ([Security](security.md)).
