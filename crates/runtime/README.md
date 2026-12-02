# process-manager-runtime

[![Rust Edition](https://img.shields.io/badge/rust-2024-f5b700.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[![License](https://img.shields.io/badge/license-MIT-89fc00.svg)](LICENSE.md)

Runtime hub between the process-manager engine and daemon interfaces.

## Overview

`process-manager-runtime` channels all interface traffic through three typed channels, so GraphQL, D-Bus and MCP servers never touch the engine directly:

- **Events** — `tokio::sync::broadcast<DomainEvent>` publishes lifecycle transitions (`Spawned`, `Running`, `Stopped`, `Crashed`, `Restarted`, `Failed`, `SignalSent`)
- **Snapshot** — `tokio::sync::watch<EngineSnapshot>` carries the current process list for query-style requests
- **Commands** — `tokio::sync::mpsc<ControlCommand>` sends `Start`/`Stop`/`Restart`/`SendSignal`/`Shutdown` to the engine loop, with `oneshot` replies

`EngineRuntime` owns the `ProcessManager` and drives the loop; `EngineHandle` is the cloneable consumer side handed to interface crates.

## Usage

```rust,no_run
use process_manager_runtime::EngineRuntime;
use std::thread;
use std::time::Duration;

let (mut runtime, handle) = EngineRuntime::with_reaper(Duration::from_millis(100))?;

// Daemon: dedicated thread; embedded: drive runtime.pump() from your own loop.
thread::spawn(move || runtime.run(Duration::from_millis(100)));

// `handle` goes to the interface servers.
let mut events = handle.subscribe();
let snapshot = handle.snapshot();
# Ok::<(), process_manager_engine::ProcessManagerError>(())
```

## License

MIT
