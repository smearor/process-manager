# MCP

`process-manager-mcp` exposes the daemon as an **MCP server** — the
agent-facing surface: a host queries processes, spawns them or follows
resource notifications without writing a GraphQL client.

## Transports

| Mode | Use |
|------|-----|
| streamable HTTP (`/mcp`) | `--mcp-listen` / `interfaces.mcp_listen` (default `127.0.0.1:7090`) — `Authorization: Bearer` like GraphQL |
| stdio | `process-managerd --mcp-stdio` — the host spawns the daemon itself; no token, tracing moves to stderr, client disconnect shuts the daemon down |

The HTTP transport enforces a `Host`-header allowlist (DNS-rebinding
protection): loopback names and the bound address always pass. Binding
`mcp_listen` to a network address is not enough — remote clients dial a
non-loopback host, which is rejected with `403` unless listed in
`interfaces.mcp_allowed_hosts` (`"host"` matches any port, `"host:port"`
is exact).

## Tools

Tools mirror the command surface in snake_case, with `schemars`-derived
input schemas on the model types:

`start_process(label, config: StartProcessArgs)`,
`start_application(label, desktop_file, config: StartApplicationArgs)`,
`stop_process(id)`, `restart_process(id)`, `send_signal(id, signal)`,
`stop_label(label)`, `restart_label(label)`, `set_rotation(id, rotation)`,
`set_rotation_label(label, rotation)`, `report_rotation(id, rotation)`,
`get_rotation(id)`, `list_processes`.

Domain rejections (unknown id, policy `FORBIDDEN`) return as tool-error
content; transport faults surface as `ErrorData`. `remote_mutation`
applies on both transports — a spawned stdio daemon is not trusted by
default.

## `processmanager://` resources

| URI | Content |
|-----|---------|
| `processmanager://processes` | the `EngineSnapshot` process list |
| `processmanager://process/{id}` | one `ProcessInfo` |
| `processmanager://allowed-commands` | effective start policy — `{remote_mutation, allowed_commands}`; the allowlist only constrains `start_process` under `remote_mutation = "allowlist"` |
| `processmanager://applications` | desktop applications installed on the daemon's host — XDG `.desktop` entries as spawnable `name`/`command`/`args`/`icon` records |

The two process resources support `resources/subscribe` — every domain
event triggers a `notifications/resources/updated` for the list URI plus
the affected process URI, so an MCP host watches without polling. The
allowlist is static daemon configuration and emits no notifications.

## When to pick MCP

- The consumer is an **agent or orchestrator** speaking MCP natively —
  the daemon becomes one of its tools.
- **Embedding**: spawn `process-managerd --mcp-stdio` as a child and
  speak JSON-RPC over pipes — no port, no token file.
