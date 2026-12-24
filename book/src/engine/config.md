# ProcessConfig

`ProcessConfig` is the unified configuration for spawning a child process, built via `TypedBuilder`.

## Overview

`ProcessConfig` encapsulates everything `ProcessManager::start()` needs to spawn a child process:

- The command to run and its arguments
- Environment variables and working directory
- Process behavior flags (forked, shell, terminate_on_exit, restart_on_exit)
- Signal configuration (kill_signal, terminate_timeout)
- Standard I/O configuration (stdin, stdout, stderr)
- Optional Wayland socket binding

The `TypedBuilder` pattern enforces required fields at compile time - only `command` is required. All other fields have sensible defaults.

## Fields

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `command` | `String` | (required) | Program name or path. Resolved via `which` if not absolute. |
| `args` | `Vec<String>` | `vec![]` | Command-line arguments passed to the program |
| `env` | `HashMap<String, String>` | `HashMap::new()` | Additional environment variables merged into the child's environment |
| `working_dir` | `Option<PathBuf>` | `None` | Working directory for the child process |
| `shell` | `bool` | `false` | Run command via `sh -c` instead of direct execution |
| `forked` | `bool` | `false` | Detach via `setsid()` in `pre_exec` - process gets its own session |
| `terminate_on_exit` | `bool` | `false` | Kill this process when `ProcessManager` is dropped |
| `kill_signal` | `KillSignal` | `Sigterm` | Signal to send on termination (`Sigterm` or `Sigkill`) |
| `terminate_timeout` | `Duration` | `2s` | Grace period before escalating from `SIGTERM` to `SIGKILL` |
| `restart_on_exit` | `bool` | `false` | Enable automatic restart on exit (requires reaper thread) |
| `restart_trigger` | `RestartTrigger` | `CrashOnly` | When to restart: `CrashOnly` (non-zero exit) or `Always` (any exit) |
| `restart_policy` | `RestartPolicy` | `Immediate` | Restart strategy: `Immediate` or `Backoff(BackoffConfig)` |
| `supervisor_strategy` | `SupervisorStrategy` | `OneForOne` | Controls which processes are restarted on crash: `OneForOne`, `OneForAll`, or `RestForOne` |
| `depends_on` | `Vec<DependencyRef>` | `vec![]` | Dependencies to wait for before starting. `DependencyRef::Label` or `DependencyRef::Id` |
| `dependency_timeout` | `Duration` | `30s` | Timeout for dependencies to become `Running` before failing |
| `cascade_stop` | `bool` | `true` | When `true`, stopping a process also stops its dependents |
| `stdin` | `StdioConfig` | `Null` | Standard input configuration |
| `stdout` | `StdioConfig` | `Null` | Standard output configuration |
| `stderr` | `StdioConfig` | `Null` | Standard error configuration |
| `socket` | `Option<Socket>` | `None` | Wayland socket - sets `WAYLAND_DISPLAY` in child environment |
| `rotation` | `Option<Rotation>` | `None` | Managed view orientation - injected as `IO_SMEAROR_ROTATION_ROTATION=<degrees>` on every spawn; survives restarts |
| `rotation_arg` | `Option<String>` | `None` | CLI flag the child takes its rotation through - appends `<flag> <degrees>` to argv when `rotation` is also set |

## Builder Flow

```mermaid
graph TD
    classDef default fill: #1e1e1e, stroke: #333333, stroke-width: 1px, color: #ffffff
    classDef required fill: #dc0073, stroke: #333333, stroke-width: 2px, color: #ffffff
    classDef optional fill: #00a1e4, stroke: #ffffff, stroke-width: 1px, color: #ffffff
    classDef build fill: #89fc00, stroke: #333333, stroke-width: 2px, color: #000

    A[".command()"] --> B[".args()"]
    B --> C[".env()"]
    C --> D[".forked()"]
    D --> E[".kill_signal()"]
    E --> F[".stdout()"]
    F --> G[".socket()"]
    G --> H[".build()"]

    class A required
    class B optional
    class C optional
    class D optional
    class E optional
    class F optional
    class G optional
    class H build
```

## Usage

### Minimal

```rust
use process_manager_engine::ProcessConfig;

let config = ProcessConfig::builder()
    .command("echo".to_string())
    .build();
```

### Full

```rust
use process_manager_engine::{ProcessConfig, StdioConfig, KillSignal, RestartPolicy, RestartTrigger, BackoffConfig};
use process_manager_socket::Socket;
use std::path::PathBuf;
use std::collections::HashMap;

let mut env = HashMap::new();
env.insert("MY_VAR".to_string(), "value".to_string());

let config = ProcessConfig::builder()
    .command("my-app".to_string())
    .args(vec!["--verbose".to_string(), "--port".to_string(), "8080".to_string()])
    .env(env)
    .working_dir(PathBuf::from("/tmp"))
    .shell(false)
    .forked(true)
    .terminate_on_exit(true)
    .kill_signal(KillSignal::Sigterm)
    .terminate_timeout(Duration::from_secs(3))
    .restart_on_exit(true)
    .restart_trigger(RestartTrigger::CrashOnly)
    .restart_policy(RestartPolicy::Backoff(BackoffConfig::default()))
    .stdin(StdioConfig::Null)
    .stdout(StdioConfig::Piped)
    .stderr(StdioConfig::Piped)
    .socket(Some(Socket::from(PathBuf::from("/run/user/1000/wayland-0"))))
    .build();
```

## Defaults Explained

- **`shell = false`**: Direct execution is safer and faster. Use `shell = true` only when you need shell features (pipes, redirects, variable expansion).
- **`forked = false`**: By default, processes share the parent's controlling terminal. Use `forked = true` for daemons that should survive terminal close.
- **`terminate_on_exit = false`**: By default, processes are left running when the manager is dropped. Use `true` for processes that should be cleaned up with the manager.
- **`kill_signal = Sigterm`**: Graceful termination by default. The process can catch `SIGTERM` and clean up.
- **`terminate_timeout = 5000`**: 5 seconds grace period before `SIGKILL` (serialized as milliseconds). Adjust for processes that need more cleanup time.
- **`restart_on_exit = false`**: By default, processes are not automatically restarted. Enable with `restart_on_exit(true)` and use the reaper thread for automatic restart with backoff.
- **`restart_trigger = CrashOnly`**: By default, only crashed processes (non-zero exit) are restarted. Use `Always` to also restart on clean exits.
- **`restart_policy = Immediate`**: By default, restarts happen immediately. Use `Backoff(BackoffConfig)` for exponential backoff with rate limiting.
- **`stdio = Null`**: All streams are null by default, suitable for background processes. Use `Piped` for output capture or `Inherit` for debugging.
- **`socket = None`**: No Wayland binding by default. Set when spawning Wayland clients.
- **`rotation = None`**: No orientation management - the daemon injects
  nothing and `GetRotation` returns `null`; the child keeps its own
  default. `Some` makes rotation a *managed* attribute:
  `IO_SMEAROR_ROTATION_ROTATION` is set on every spawn, `set_rotation`
  updates the live value (`ROTATION_CHANGED` event), and the current
  value rides into the next incarnation on `restart`/`restart_on_exit`
  because `set_rotation` swaps the stored `Arc<ProcessConfig>`.
- **`rotation_arg = None`**: Rotation reaches the child via the
  environment only. Set e.g. `"--rotation"` when the child parses a
  flag instead - the daemon appends it to the spawn argv. Opt-in
  because an unknown flag would break programs that reject extra
  arguments.

## Serde

`ProcessConfig` implements `Serialize` and `Deserialize`, making it suitable for JSON/TOML configuration files. All nested types (`StdioConfig`, `KillSignal`, `Socket`) also implement serde traits.
