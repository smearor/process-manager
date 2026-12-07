# Daemon Configuration

`daemon.toml` at `$XDG_CONFIG_HOME/process-manager/daemon.toml` —
every section and field is optional and falls back to its default.
A missing default-path file is fine; a missing `--config` file is an
error; a parse error always fails loudly.

```toml
[interfaces]
# GraphQL HTTP/WS listen address (http://ADDR/graphql).
graphql_listen = "127.0.0.1:7080"
# MCP streamable-HTTP listen address.
mcp_listen = "127.0.0.1:7090"
# Extra Host header values the MCP endpoint accepts (DNS-rebinding
# guard). Needed when mcp_listen is network-reachable: remote clients
# send the address they dialed (e.g. "192.168.178.81" or
# "smearor.local:7090") - "host" matches any port, "host:port" is exact.
# mcp_allowed_hosts = ["192.168.178.81", "smearor.local"]

[limits]
# Maximum number of managed processes (unset = unlimited).
# max_processes = 32

[security]
# Mutation gate: "off" = read-only, "token" = any authenticated caller
# may mutate, "allowlist" = startProcess must also name a command in
# allowed_commands.
remote_mutation = "token"
# Commands allowed for remote start under "allowlist".
allowed_commands = ["firefox", "gnome-terminal"]

[security.auth]
# false = interfaces accept unauthenticated calls (trusted environments only).
enabled = true
```

## Overrides

CLI flags win over the file: `--graphql-listen`/`--mcp-listen` replace
the listen addresses; `--dbus` chooses the bus name. Everything else —
`remote_mutation`, `allowed_commands`, `max_processes`, `auth.enabled`
— is config-only.

## `remote_mutation` in practice

| Value | Effect |
|-------|--------|
| `"off"` | every mutation returns `FORBIDDEN` — the daemon is read-only |
| `"token"` (default) | authenticated callers may mutate freely |
| `"allowlist"` | `startProcess` additionally requires `config.command ∈ allowed_commands`; other mutations unaffected |

The policy is enforced in `InterfaceAuth` — GraphQL and MCP-HTTP share
it; MCP-stdio applies it too (a spawned daemon is not automatically
trusted).
