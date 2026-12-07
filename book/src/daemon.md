# Daemon

`process-managerd` is the session process manager daemon — it owns the
engine, runs the runtime loop and spawns the interfaces. One binary,
all surfaces wired in.

## Lifecycle

1. `Args::parse()` — CLI flags.
2. `DaemonConfig::load` — `daemon.toml` with flag overrides applied.
3. `AuthToken::generate()` — ephemeral 256-bit token written to
   `$XDG_RUNTIME_DIR/process-manager/auth.token` (`0600`).
4. `EngineRuntime::with_reaper(100ms)` on its own thread.
5. Spawn GraphQL, D-Bus and MCP servers — all holding the same
   `EngineHandle` and `InterfaceAuth`.
6. `wait_for_shutdown_and_stopping()` — `SIGTERM`/`SIGINT` or a remote
   `Shutdown` runs the graceful `stop_all` path (TERM → timeout →
   KILL escalation per process).

The GraphQL and MCP binds abort the daemon if they fail; a missing
D-Bus session bus only logs a warning — headless starts stay viable.

## What's inside

- **[Command Line](daemon/cli.md)**: `--graphql-listen`,
  `--mcp-listen`, `--dbus`, `--mcp-stdio`, `--config`, `--log-level`
  and the `service` subcommand.
- **[Configuration](daemon/config.md)**: `daemon.toml` —
  `interfaces`/`limits`/`security`, plus how CLI flags override.
- **[systemd](daemon/systemd.md)**: the user unit and
  `service install --now`.

## Auth token

The token is generated per start — never persisted in config, never
reused across restarts. Clients read it from the runtime dir file
(`0600`, same-UID); passing it by hand is possible but rarely needed.
`security.auth.enabled = false` disables the check entirely for
trusted-only environments.
