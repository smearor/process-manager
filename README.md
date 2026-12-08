# process-manager

[![Rust Edition](https://img.shields.io/badge/rust-2024-f5b700.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[![License](https://img.shields.io/badge/license-MIT-89fc00.svg)](LICENSE.md)
[![Book](https://img.shields.io/badge/book-mdBook-00a1e4.svg)](https://smearor.github.io/smearor-wrot-process-manager/book/)

Session-scoped process manager for the Smearor ecosystem — one engine,
three wire interfaces, three clients. Run it as a session daemon
(shared) or embed the engine in your application (embedded).

## Overview

`process-manager` consolidates ad-hoc child-process tracking into a
single service: `process-managerd` owns a `ProcessManager` engine and
exposes it through **GraphQL**, **D-Bus** and **MCP** — a typed client
library, a scriptable CLI and an Adwaita overview app consume it.

## Interfaces

| Interface | Default | Use |
|-----------|---------|-----|
| GraphQL (HTTP + WS) | `127.0.0.1:7080` | typed clients — queries, mutations, `processEvents` subscription |
| D-Bus | `io.smearor.ProcessManager1` | session-local tooling, no token |
| MCP | `127.0.0.1:7090` + stdio | agents: tools + `processmanager://` resources |

## Quick start

### Shared — the daemon

```bash
process-managerd                       # binds the three interfaces
process-manager-cli list               # scriptable client
process-manager-cli start -- sleep 60  # spawn, prints the id
process-manager-gtk                    # Adwaita overview app
```

### Embedded — engine only

```rust
use process_manager_engine::{ProcessConfig, ProcessManager};

let manager = ProcessManager::new();
let config = ProcessConfig::builder().command("sleep".to_string())
    .args(vec!["60".to_string()]).build();
let id = manager.start("worker", &config)?;
manager.stop(id)?;
```

## Workspace structure

| Crate | Role |
|-------|------|
| [`process-manager-model`](crates/model/) | Shared domain types (`ProcessConfig`, `ProcessState`, `ProcessId`, `ProcessInfo`, `DomainEvent`, `StartProcessArgs`) + feature-gated wire bindings |
| [`process-manager-engine`](crates/engine/) | `ProcessManager`, reaper, restart policies, supervisor strategies, dependencies; re-exports the model |
| [`process-manager-runtime`](crates/runtime/) | `EngineRuntime`/`EngineHandle` hub: broadcast events, watch snapshot, mpsc commands + `InterfaceAuth` |
| [`process-manager-socket`](crates/socket/) | Wayland socket paths (`Socket`, `SocketBuilder`, `SocketManager`) |
| [`process-manager-applications`](crates/applications/) | XDG `.desktop` discovery → `DesktopApplication` records for the `applications` query / `processmanager://applications` resource |
| [`process-managerd`](crates/daemon/) | The daemon binary: config, auth token, interface wiring, systemd unit |
| [`process-manager-graphql`](crates/graphql/) | GraphQL surface (axum + async-graphql) |
| [`process-manager-dbus`](crates/dbus/) | `io.smearor.ProcessManager1` on the session bus |
| [`process-manager-mcp`](crates/mcp/) | MCP tools + resources (stdio, streamable HTTP) |
| [`process-manager-client`](crates/client/) | Typed cynic client + reconnecting subscriptions |
| [`process-manager-cli`](crates/cli/) | Scriptable CLI |
| [`process-manager-gtk`](crates/gtk/) | Adwaita overview app |

## Documentation

The mdBook covers architecture, daemon configuration, all three
interfaces, client usage and migration:
[book](https://smearor.github.io/smearor-wrot-process-manager/book/) —
local build: `cd book && mdbook build`.

## License

MIT
