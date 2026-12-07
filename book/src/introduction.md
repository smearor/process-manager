# Introduction

Welcome to the documentation for `smearor-wrot-process-manager`.

`process-manager` is a Rust workspace that turns ad-hoc child-process
tracking into a **session-scoped process manager daemon**: one binary
owns a `ProcessManager` engine, publishes its state through a runtime
hub, and serves three typed wire surfaces — GraphQL, D-Bus and MCP —
to any number of clients (a typed client library, a scriptable CLI and
an Adwaita overview app).

## Why a process manager daemon?

Both `smearor-wrot` (the Wayland compositor) and `smearor-swipe-launcher`
(the desktop launcher) spawn and track child processes — compositor
clients, terminal commands, desktop applications. Previously each
carried its own ad-hoc tracking: `launch_application()` returning a raw
`Child` handle in wrot, duplicated `TrackedProcess` bookkeeping with
manual `/proc` polling in the launcher. The process manager consolidates
that into a single, remotely observable service:

1. **One engine, many consumers.** `process-managerd` holds the process
   table; any application can query, start, stop or signal processes
   through the same typed operations — no private spawn-and-pray.
2. **Observable lifecycle.** Every spawn, state transition, exit and
   restart broadcasts a `DomainEvent`; clients subscribe instead of
   polling `/proc`.
3. **Deliberate supervision.** Restart policies, supervisor strategies
   and dependency declarations are engine features, not shell glue —
   `SIGTERM` escalation to `SIGKILL`, zombie-free reaping and
   `terminate_on_exit` come along for free.
4. **Interfaces are wire protocols, not widgets.** GraphQL for typed
   clients, D-Bus for session-local tooling, MCP for agents — all
   backed by the same runtime handle and the same auth policy.

## Where it sits in the stack

```mermaid
graph TD
    classDef app fill: #dc0073, stroke: #ffffff, stroke-width: 2px, color: #ffffff
    classDef lib fill: #89fc00, stroke: #333333, stroke-width: 2px, color: #000000
    classDef daemon fill: #00a1e4, stroke: #ffffff, stroke-width: 2px, color: #ffffff
    classDef hw fill: #1e1e1e, stroke: #00a1e4, stroke-width: 2px, color: #ffffff

    Apps["Consumers<br/><small>smearor-wrot · swipe-launcher · agents · scripts</small>"]:::app
    Client["process-manager-client / -cli / -gtk<br/><small>typed client + front-ends</small>"]:::lib
    Commons["smearor-commons<br/><small>runtime hub · auth token · xdg · tracing</small>"]:::lib
    Daemon["process-managerd<br/><small>engine + runtime + GraphQL / D-Bus / MCP</small>"]:::daemon
    OS["session scope<br/><small>managed child processes · systemd user unit</small>"]:::hw

    Apps --> Client
    Apps -->|"queries · mutations · subscriptions"| Daemon
    Client --> Daemon
    Daemon --> Commons
    Daemon --> OS
```

- **`smearor-commons`** supplies the plumbing: `RuntimeHub`
  (broadcast/watch/mpsc channels), `AuthToken` at the XDG runtime dir,
  tracing init and the shutdown wait. This book assumes it where noted.
- **`smearor-wrot-process-manager`** (this repository) supplies the
  *process domain*: `ProcessConfig` → spawn → `ProcessState` → exit →
  restart, all of it wire-exposed.
- **`smearor-wrot` / `smearor-swipe-launcher`** are the reference
  consumers — the daemon was extracted from their duplicated tracking.

## What lives in this workspace

| Crate | Role |
|-------|------|
| `process-manager-model` | The shared vocabulary: `ProcessId`, `Label`, `ProcessInfo`, `ProcessState`, `ProcessConfig`, `StartProcessArgs`, `DomainEvent`, `Signal`/`KillSignal` — plus feature-gated wire bindings (`async-graphql`, `cynic`, `zbus`, `schemars`) |
| `process-manager-engine` | `ProcessManager` itself: spawn/stop/restart/signal, reaper thread, restart policies, supervisor strategies, dependencies |
| `process-manager-runtime` | `EngineRuntime`/`EngineHandle` on the commons hub + `InterfaceAuth` (token check + `remote_mutation` policy) |
| `process-manager-socket` | Wayland socket path management (`Socket`, `SocketBuilder`, `SocketManager`) — engine-side `WAYLAND_DISPLAY` wiring |
| `process-managerd` | The daemon binary: config + CLI + auth token + interface wiring + systemd unit |
| `process-manager-graphql` / `-dbus` / `-mcp` | The three wire surfaces, all backed by the same `EngineHandle` |
| `process-manager-client` | The typed client library — `cynic` documents, reconnecting subscriptions |
| `process-manager-cli` | The scriptable command-line front-end |
| `process-manager-gtk` | The Adwaita overview app |

## Reading this book

- **[Quick Start](quickstart.md)** — daemon up, first managed process
  via CLI and client library.
- **[Architecture](architecture.md)** — the hub pattern, the command
  and event paths, and how the crates compose.
- **[Daemon](daemon.md)** — CLI flags, `daemon.toml`, systemd.
- **[Interfaces](interfaces.md)** / **[Clients](clients.md)** — the
  three wire surfaces and the three consumers.
- **[process-manager-engine](engine/index.md)** — the engine API
  reference for direct (embedded) embedding.
- **[Security](security.md)** — token auth and the mutation policy.
