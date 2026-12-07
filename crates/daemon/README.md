# process-managerd

[![Rust Edition](https://img.shields.io/badge/rust-2024-f5b700.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[![License](https://img.shields.io/badge/license-MIT-89fc00.svg)](LICENSE.md)

Session-scoped process manager daemon.

## Overview

`process-managerd` owns the `ProcessManager` and the `EngineRuntime` loop. The interface servers (GraphQL, D-Bus, MCP) attach to the `EngineHandle` in later phases.

- **Config**: `$XDG_CONFIG_HOME/process-manager/daemon.toml` (`interfaces`, `limits`, `security` sections; all optional)
- **Auth token**: 256-bit ephemeral token at `$XDG_RUNTIME_DIR/process-manager/auth.token` (mode `0600`), regenerated on every start
- **Shutdown**: `SIGTERM`/`SIGINT` stop the runtime and all managed processes (with `SIGTERM` → `SIGKILL` escalation)

## Usage

```
process-managerd [--config <path>] [--graphql-listen [<addr>]] [--mcp-listen [<addr>]] [--dbus [<name>]] [--mcp-stdio] [--log-level <filter>]
```

## systemd

```sh
cp process-managerd.service ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user enable --now process-managerd
```

## License

MIT
