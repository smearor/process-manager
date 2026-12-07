# Interfaces

Three wire surfaces sit on the same `EngineHandle` — every operation
maps onto the same `ControlCommand` channel and `DomainEvent`
broadcast, so a process started via GraphQL is visible, controllable
and event-emitting on D-Bus and MCP identically.

| Surface | Crate | Transport | Auth |
|---------|-------|-----------|------|
| GraphQL | `process-manager-graphql` | HTTP + WebSocket (`127.0.0.1:7080`) | `Authorization: Bearer`, `authToken` in `connection_init` |
| D-Bus | `process-manager-dbus` | session bus `io.smearor.ProcessManager` | none — the bus is same-UID scoped |
| MCP | `process-manager-mcp` | streamable HTTP (`127.0.0.1:7090`) + stdio | Bearer on HTTP, none on stdio |

## Shared semantics

- **Queries** read the watch-published `EngineSnapshot` — always a
  consistent process list.
- **Mutations** dispatch `ControlCommand`s through the `mpsc` channel
  and wait for the oneshot reply — the typed result crosses back as
  the wire result.
- **Events** consume the `broadcast<DomainEvent>` — WS `next` frames,
  D-Bus signals, MCP resource notifications.
- **`remote_mutation`** gates every mutation on every transport
  (`off`/`token`/`allowlist`, see [Configuration](../daemon/config.md)).
- **`allowedCommands`** (GraphQL query, `security.allowed_commands`)
  lets clients surface the daemon-known command list.

## Picking one

- **GraphQL** — typed clients: `process-manager-client`, CLI and GTK
  ride it exclusively.
- **D-Bus** — session-local tooling and desktop integration without
  HTTP or tokens (`busctl`, scripts, other session services).
- **MCP** — agents and orchestrators: tools for operations,
  `processmanager://` resources for reads, stdio for spawned
  embedding.

Details per surface: [GraphQL](interfaces/graphql.md) ·
[D-Bus](interfaces/dbus.md) · [MCP](interfaces/mcp.md).
