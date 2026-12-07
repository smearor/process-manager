# Daemon Command Line

```bash
process-managerd [OPTIONS] [COMMAND]
```

| Flag | Shape | Purpose |
|------|-------|---------|
| `--config <path>` | value | explicit `daemon.toml`; defaults to `$XDG_CONFIG_HOME/process-manager/daemon.toml` |
| `--graphql-listen [<addr>]` | optional value | override `interfaces.graphql_listen`; bare = `0.0.0.0:7080` |
| `--mcp-listen [<addr>]` | optional value | override `interfaces.mcp_listen`; bare = `0.0.0.0:7090` |
| `--dbus [<NAME>]` | optional value | serve the bus under `NAME`; bare = `io.smearor.ProcessManager` — a custom name lets a second daemon coexist |
| `--mcp-stdio` | bool | serve MCP on stdin/stdout only — for MCP hosts that spawn the daemon (no HTTP/D-Bus, tracing moves to stderr) |
| `--log-level <filter>` | value | `EnvFilter` spec; defaults to `RUST_LOG` or `info` |

Listen addresses are `SocketAddr`s — `127.0.0.1:7080` keeps loopback,
`0.0.0.0:7080` exposes the interface to the network (it stays protected
by the bearer token and `remote_mutation`).

## `service` subcommand

```bash
process-managerd service install [--now]
process-managerd service uninstall
```

`install` writes a systemd user unit under `systemd/user/` resolved to
the running binary and enables it; `--now` starts it immediately
([systemd](systemd.md)).

## Examples

```bash
# all defaults
process-managerd

# expose GraphQL to the network on the default port
process-managerd --graphql-listen

# a second instance next to the main daemon
process-managerd --graphql-listen 127.0.0.1:7085 \
                 --mcp-listen 127.0.0.1:7095 \
                 --dbus io.smearor.ProcessManager2 \
                 --config /tmp/second.toml

# spawned by an MCP host
process-managerd --mcp-stdio
```
