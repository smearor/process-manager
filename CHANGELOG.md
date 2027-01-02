# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Unreleased

### Changed

- `process-managerd` gained a `service install [--now]`/`service uninstall` subcommand installing the systemd user unit via `smearor-commons-daemon::ServiceUnit` (atomic write to `$XDG_CONFIG_HOME/systemd/user/`, `ExecStart` resolved from the running binary, `daemon-reload` + `enable`); the `cli` module split into `cli/{args,commands,service_action}.rs`
- `process-managerd` sends `sd_notify` `READY=1` after the runtime started and `STOPPING=1` on shutdown signal (via `wait_for_shutdown_and_stopping`); the unit file is `Type=notify` with `WatchdogSec=30s` (fed by `RuntimeLoop::run` per iteration) and `TimeoutStopSec=15s` for the child-escalation budget
- `process-managerd` now builds on `smearor-commons-xdg`/`smearor-commons-daemon` (path deps): `AppDirs` for XDG resolution, `AuthToken` (redacted `Debug`/`Display`, mode-0600 write enforced on existing files), `init_tracing` and `wait_for_shutdown_signal` - the local `paths.rs`/`auth.rs` modules were removed
- `process-manager-runtime` uses `smearor-commons-daemon`'s generic `RuntimeHub`/`RuntimeHandle<E, S, C>` - `EngineHandle` is now a type alias over the domain types and gains `send_confirmed`/`send_confirmed_within` confirmation semantics (matching event + post-mutation snapshot, `Confirmed`/`DispatchError` re-exported)
- `EngineSnapshot` is now a type alias over `smearor-commons-daemon::DaemonSnapshot<Vec<ProcessInfo>>` — `snapshot.processes` becomes `snapshot.state`; the revision counter is hub-owned (`RuntimeHub::publish_state` bumps it), `EngineRuntime` no longer tracks it; `SnapshotRevision` was removed in favour of `DaemonSnapshotRevision`
- `EngineRuntime` implements `smearor-commons-daemon::RuntimeLoop` - the loop skeleton (`drain_commands`, `pump`, `run`) comes from the trait's default methods; `handle_command`, `drain_engine_events`, `publish_snapshot`, `hub` and `is_shutdown` stay domain-side
- `ControlCommand` reply channels use the `Reply<T, E>`/`ReplyReceiver<T, E>` aliases (from `smearor-commons-daemon`, `E` defaulting to `ProcessManagerError`)
- `InterfaceAuth`/`RemoteMutationPolicy` are re-exports of `smearor-commons-daemon`'s shared types now - `remote_mutation` became `Option<RemoteMutationPolicy>` (`None` = no policy, permissive); the `check_mutation`/`check_command_allowed` → `PolicyError` mapping moved to the local `InterfaceAuthPolicy` extension trait
- `ProcessConfig.terminate_timeout_ms`/`dependency_timeout_ms` renamed to `terminate_timeout`/`dependency_timeout` and changed to `std::time::Duration` - serialized as integer milliseconds, so the wire format stays the same
- `ProcessEventData.exit_code`/`exit_signal` are now the `ExitCode`/`ExitSignal` newtypes (wrap `i32`; `ExitSignal` stays raw since `Signal` only covers sendable signals)
- `ProcessInfo.spawn_sequence` and `Process.spawn_sequence` are now the `SpawnSequence` newtype (wraps `u64`, `Ord`/`Display`/serde) instead of a bare `u64`
- **Generic `SocketBuilder` API**: `SocketBuilder::build(&Option<String>)` split into `build_named(socket_name)` (validates an explicit name) and `build_unique(base_name)` (generates a unique name with the caller's prefix). The hardcoded `smearor-wrot` prefix was removed - consumers pass their own base name. `SocketManager::create` split accordingly into `create_named` and `create_unique`
- **Workspace restructure (Phase 1 of the refactoring concept)**: workspace members moved to `crates/*`; the `process-manager` crate is split into `process-manager-model` (serializable domain types: `ProcessConfig`, `ProcessState`, `ProcessId`, `ProcessInfo`, `ProcessExitEvent`, `Label`, restart/supervisor/dependency/signal/stdio types) and `process-manager-engine` (`ProcessManager`, `Process`, `RestartState`, reaper loop). `process-manager-engine` re-exports all model types, keeping the previous import surface. `process-manager-socket` moved to `crates/socket` unchanged. `process-manager-model` declares empty `async-graphql`, `cynic`, `mcp`, `zbus` features for later interface derives.

### Added

- **`io.smearor.Style1` forwarding gained `Stylesheet`/`StyleMode`** (smearor-theme-model bump): `SetStylesheet`/`SetStyleMode` (+ `*Label` batch variants) on `io.smearor.ProcessManager1.Style`, `setStylesheet`/`setStyleMode` GraphQL mutations, MCP tools `set_stylesheet`/`set_style_mode`, CLI `style set-stylesheet`/`style set-style-mode`, `StyleReportInput` fields and live `Properties.Set` forwarding - the desired state carries into the next incarnation via `IO_SMEAROR_STYLE_STYLESHEET`/`IO_SMEAROR_STYLE_MODE`
- **GraphQL interface (Phase 4 of the refactoring concept)**: new crate `process-manager-graphql` (axum + async-graphql) serving the daemon's first remote interface on `interfaces.graphql_listen` (default `127.0.0.1:7080`). Queries `processes`/`process(id|label)`; mutations `startProcess`/`stopProcess`/`restartProcess`/`sendSignal`/`shutdown` dispatching `ControlCommand`s through the runtime handle; subscription `processEvents(kinds, label)` over `graphql-transport-ws` streaming `DomainEvent`s with a synthetic `LAGGED` notice on broadcast drops. `schema.graphql` is checked in with a snapshot test (`export_schema` bin regenerates it).
- `process-managerd` spawns the GraphQL server on the main tokio runtime and enforces the spec's auth design: ephemeral `AuthToken` required as `Authorization: Bearer` on `POST /graphql` and as `authToken` in the WS `connection_init` payload (`security.auth.enabled` can disable it); `security.remote_mutation` is enforced per-mutation (`off` = read-only, `allowlist` restricts `startProcess` to `security.allowed_commands` commands).
- `process-manager-model`: `async-graphql` feature now derives `Enum` on `EventKind`/`ProcessState`/`Signal`/`KillSignal`/`StdioConfig`, `scalar!` on `ProcessId`/`Label`/`ExitCode`/`ExitSignal`/`SpawnSequence`, and `SimpleObject` on `ProcessEventData`; `EventKind::Lagged` added as the synthetic interface-facing kind. `ProcessInfo` itself derives `SimpleObject`/`ComplexObject` as `type Process` (stable wire name) - `config` is `#[graphql(skip)]`'d and served through a `ComplexObject` resolver as serialized JSON, so the query layer returns `ProcessInfo` without a hand-maintained projection.
- `SecurityConfig.allowed_commands` (`HashSet<String>`) and nested `security.auth` (`AuthConfig.enabled`, default `true`) daemon-config sections.
- **Desktop-application discovery**: new crate `process-manager-applications` scans the XDG applications directories into `DesktopApplication` records (`id`/`path`/`name`/`command`/`args`/`icon` plus `GenericName`/`Comment`/`Keywords`/`Categories` metadata, Exec field codes stripped, `Hidden`/`NoDisplay` skipped) - exposed as the GraphQL `applications` query, the MCP `processmanager://applications` resource, the D-Bus `ListApplications` method (JSON string payload, same wire convention as `ListProcesses`) and the client crate's `applications()` method, so remote clients offer the daemon host's programs rather than a local scan's.
- **D-Bus interface (Phase 5 of the refactoring concept)**: new crate `process-manager-dbus` (zbus) serving `io.smearor.ProcessManager1` at `/io/smearor/ProcessManager` on the session bus. Methods `StartProcess(label, config_json)`/`StopProcess`/`RestartProcess`/`SendSignal`/`SendSignalLabel`/`StopLabel`/`RestartLabel`/`ListProcesses`/`Shutdown`; one typed signal per `EventKind` carrying `ProcessEventData` (`(tusssaiaias)`) plus a synthetic `ProcessLagged` on broadcast drops. Complex payloads travel as JSON strings (`StartProcessArgs` config, `ListProcesses` result) since `ProcessConfig`/`ProcessInfo` cannot be D-Bus structs; primitives cross typed (`ProcessId` = `t`, `Label`/`Signal`/`ProcessState` = `s`). No token auth - the session bus is same-UID scoped, so `remote_mutation` (HTTP-only) does not apply. `process-managerd --dbus [NAME]` overrides the well-known bus name (default `io.smearor.ProcessManager`) so a second daemon instance can coexist.
- `process-manager-model`: `zbus` feature adds `zbus::Type` impls for `ProcessId`/`Label`/`Signal`/`ProcessState`/`ExitCode`/`ExitSignal`/`ProcessEventData`; new `StartProcessArgs` type is the serializable spawn-args subset of `ProcessConfig` shared by remote interfaces - the GraphQL `ProcessConfigInput` conversion now delegates to it.
- **MCP interface (Phase 6 of the refactoring concept)**: new crate `process-manager-mcp` (rmcp) exposing the daemon to MCP hosts. Tools `start_process`/`stop_process`/`restart_process`/`send_signal`/`stop_label`/`restart_label`/`list_processes` with schemars-derived input schemas; resources `processmanager://processes` + `processmanager://process/{id}` template with `resources/subscribe` pushing `notifications/resources/updated` on domain events, plus `processmanager://allowed-commands` reporting the effective start policy (`{remote_mutation, allowed_commands}` - the MCP counterpart of the GraphQL `allowedCommands` query) and `processmanager://applications` listing the daemon host's desktop applications. Two transports: stdio (`process-managerd --mcp-stdio` for MCP hosts spawning the daemon - unauthenticated, tracing moves to stderr, disconnect shuts the daemon down) and streamable HTTP on `interfaces.mcp_listen` (default `127.0.0.1:7090`) with the same Bearer-token middleware as GraphQL. `security.remote_mutation` applies to both transports. The HTTP transport enforces the rmcp `Host`-header allowlist (DNS-rebinding guard); `interfaces.mcp_allowed_hosts` admits extra `host`/`host:port` entries for remote clients.
- `process-manager-runtime`: `InterfaceAuth` + `PolicyError` moved here from the graphql crate - both HTTP interfaces now share the bearer check and the `remote_mutation`/`allowed_commands` policy (transport-agnostic `accepts_bearer`/`accepts_token`; graphql keeps the header/WS-payload extraction).
- `process-manager-model`: `mcp` feature derives `schemars::JsonSchema` on `StartProcessArgs`/`ProcessId`/`Label`/`Signal`/`KillSignal`/`StdioConfig` for MCP tool input schemas.
- **Typed client (Phase 7 of the refactoring concept)**: new crate `process-manager-client` with `ProcessManagerClient` covering all GraphQL operations - queries `processes`/`process(id|label)`, mutations `startProcess`/`stopProcess`/`restartProcess`/`sendSignal`/`shutdown` as cynic-generated operations POSTed via reqwest (rustls), plus `event_stream()`/`events()` exposing the `processEvents` subscription over `graphql-transport-ws` (`graphql-ws-client` on a `tokio-tungstenite` socket, `authToken` riding in the `connection_init` payload). `events()` reconnects with exponential backoff (250 ms doubling to 5 s) after transport drops. The connection actor runs spawned on the tokio runtime (unlike `graphql-ws-client`'s poll-joined `builder.subscribe()`, which would starve keepalives between consumer polls), and `subscribe` resolves only once the `subscribe` frame has been written to the socket - closing the race where a mutation fired right after subscribing overtook the server-side subscription registration and lost the first events. `Endpoint::resolve` reads flag/env > `~/.config/process-manager/client.toml` > `http://127.0.0.1:7080/graphql`; the bearer token loads from `$XDG_RUNTIME_DIR/process-manager/auth.token`. Convenience API `start_process(&Label, &StartProcessArgs)`/`stop_process`/`restart_process`/`send_signal`/`shutdown` map to `ClientError` (`Http`/`Ws`/`Subscription`/`Protocol`/`Graphql` preserving `extensions.code`/`FieldNotFound`/`Decode`).
- New GraphQL query `allowedCommands` serving `security.allowed_commands` (sorted; enforced only under `remote_mutation = "allowlist"`) so clients can surface daemon-known commands - exposed via `ProcessManagerClient::allowed_commands()`.
- `process-manager-model`: `cynic` feature generates `schema` bindings from `crates/graphql/schema.graphql` (`use_schema!`) plus `impl_scalar!` for `ProcessId`/`Label`/`SpawnSequence`/`ExitCode`/`ExitSignal` and `ProcessConfig` as `JSON`; `cynic::Enum`/`Variable` are implemented manually for `EventKind`/`ProcessState`/`Signal`/`KillSignal`/`StdioConfig` so serde stays own-side. Serde names on those enums unified to the GraphQL `SCREAMING_SNAKE_CASE` wire vocabulary, `StartProcessArgs`/`ProcessInfo`/`ProcessEventData` to `camelCase` - the model serde shape now IS the GraphQL wire shape, letting the client decode `ProcessInfo`/`ProcessEventData` without a DTO (daemon TOML config is unaffected - it never serializes these types).
- **GTK overview app (Phase 9 of the refactoring concept)**: new binary `process-manager-gtk` - an Adwaita (`libadwaita`) remote GTK4 client on `process-manager-client` (`adw::Application`/`ApplicationWindow`, `ToolbarView` + `HeaderBar`, `WindowTitle` subtitle = connection state, `ToastOverlay` for action results). A `ColumnView` lists every process (ID/PID/Label/Program/State/Uptime/Restarts) with live updates: a tokio runtime thread owns the client + `events()` subscription and pushes snapshots over `async_channel` into the GTK main context (any domain event or `LAGGED` triggers a re-fetch). Header-bar actions `Stop`/`Restart`/`Signal` act on the selected row and a `Start...` button opens a start dialog offering known programs - `Type=Application` `.desktop` entries scanned from the XDG applications directories (`freedesktop_entry_parser`, `Exec` field codes stripped, `Hidden`/`NoDisplay` skipped) merged with the daemon's `allowed_commands` allowlist - alongside free-form fields (label, command, args, env); the dialog dispatches `startProcess` and the allowlist is refetched on every connect; uptime cells re-render every second via `items_changed` rebinds. Session-reconnect loop (3s) keeps the app running through daemon restarts: the subscription uses the fail-fast `event_stream()` so a dropped daemon ends the session, and every retry rebuilds the client - re-resolving the `auth.token` file, which is what lets the app attach to a *new* daemon instance (a restarted daemon generates a fresh token). Connection state shows in the `WindowTitle` subtitle ("Connecting..." until the first session lands), disconnects clear the stale process list, and repeated identical failures toast only once; action results and errors arrive as `adw::Toast`s. Fluent i18n per the robofigure convention (`i18n/{en,de}/process-manager-gtk.ftl`, `i18n-embed` + `rust-embed`, `fl!` macro). Endpoint resolves `PROCESS_MANAGER_ENDPOINT` > client.toml > default, same as the CLI.
- `ProcessInfo` gains `spawned_at: Option<SpawnedAt>` (new `SpawnedAt` epoch-millis newtype with `elapsed()`; refreshed on every respawn, `None` while waiting on dependencies) and `restart_count: u32` (`#[serde(default)]` so older daemons' responses still decode) - powers the Uptime/Restarts columns across clients; engine `Process` tracks `spawned_at` on spawn/restart/waiting-placeholder paths. `process-manager-cli list`/`show` surface both fields too.
- `process-manager-engine` also re-exports `SpawnedAt` and `StartProcessArgs` from the model, completing the previous import surface.
- **Debian packaging**: `cargo-deb` metadata on `process-managerd` and `process-manager-gtk` produces `target/debian/*.deb`. The daemon package ships `/usr/bin/process-managerd`, the packaged systemd **user** unit at `/usr/lib/systemd/user/` (`ExecStart=/usr/bin/process-managerd`) plus a `user-preset` enabling it for all users via `graphical-session.target`; `postinst`/`postrm` manage the `systemctl --global` enablement. The GTK package ships the binary and a `process-manager-gtk.desktop` launcher entry; `depends = "$auto"` resolves `libgtk-4-1`/`libadwaita-1-0`.
- **mdBook documentation (Phase 12 of the refactoring concept)**: `book/` rewritten in the `smearor-commons`/`robofigure-rs` style - `smearor.css`/`smearor.js` assets, coal default theme, `mdbook-mermaid` preprocessor, git-repository-url. `SUMMARY.md` reorganized into Introduction / Quick Start / Architecture / Domain Model / Runtime Hub / Daemon (command line, `daemon.toml`, systemd) / Interfaces (GraphQL, D-Bus, MCP) / Clients (library, CLI, GTK) / Events & Subscriptions, keeping the engine/socket API pages and the usage examples; License, Code of Conduct and Security include the repo-root documents.
- **Scriptable CLI (Phase 8 of the refactoring concept)**: new binary crate `process-manager-cli` on `process-manager-client` - subcommands `list`, `show`, `start` (`--label`/`--env K=V`/`--cwd`/`--shell`/`--forked`/`--terminate-on-exit`/`--kill-signal`/`--terminate-timeout-ms`/`--restart`/`--stdin|stdout|stderr` mapped onto `StartProcessArgs`; label defaults to the command's base name), `stop`, `restart`, `signal <SIGNAL> <id|--label>`, `events` (reconnecting follow-mode with `--kind`/`--label` filters) and `shutdown`. `show`/`stop`/`restart`/`signal` take a positional process id or `--label` (clap-enforced one-of); enum flags parse their serde wire names case-insensitively (`sigterm`, `signal-sent`, `SIGUSR1` all land). Output renders as `tabled` tables or key-per-line; the global `--json` flag emits the model's camelCase serde shape verbatim (`events` streams NDJSON). Errors report via `miette` with exit !=0 - GraphQL `errors` payloads surface including `extensions.code`, and domain `false` results (`stop` on a dead process, empty restart) exit nonzero too.
- Remote `Shutdown` (GraphQL mutation and D-Bus method) now actually terminates the daemon: interfaces notify a shared `Arc<Notify>` that `main` races against the signal wait in `tokio::select!`; previously only the engine runtime exited and the daemon hung as a zombie.
- `Label` newtype wrapping `String` with `#[serde(transparent)]` - type-safe process labels for grouped operations and dependency references, consistent with `ProcessId`
- `DependencyRef::label()` and `DependencyRef::id()` convenience constructors accepting `impl Into<Label>` / `impl Into<ProcessId>`
- `From<u64> for ProcessId` - enables `DependencyRef::id(42u64)`
- `ProcessId`, `ProcessInfo`, `ProcessExitEvent`, `ExitedProcess` now use `Label` instead of `String` for label fields
- `ProcessManager` methods accept `impl Into<Label>` for label parameters (`start`, `stop_label`, `restart_label`, `get_by_label`, `pids_by_label`, `send_signal_label`, `start_with_deps`, `group_members`)
- `ProcessManager::get_label()` returns `Option<Label>` instead of `Option<String>`
- `ProcessManager::labels()` returns `Vec<Label>` instead of `Vec<String>`
- `ProcessManagerError::DependencyTimeout.dependency` changed to `Option<DependencyRef>` (was `DependencyRef`)
- Book page: `process/label.md`
- **Daemon `process-managerd` (Phase 3 of the refactoring concept)**: new crate `crates/daemon` (package + binary `process-managerd`) - clap CLI (`--config`, `--graphql-listen`, `--mcp-listen`, `--log-level`), `DaemonConfig` from `$XDG_CONFIG_HOME/process-manager/daemon.toml` (`interfaces`/`limits`/`security` sections, `remote_mutation` policy = `RemoteMutationPolicy` in `process-manager-runtime`), ephemeral 256-bit auth token at `$XDG_RUNTIME_DIR/process-manager/auth.token` (mode 0600), `SIGTERM`/`SIGINT` graceful shutdown via `ControlCommand::Shutdown` + `stop_all()`, systemd user unit `process-managerd.service`
- **Runtime hub (Phase 2 of the refactoring concept)**: new crate `process-manager-runtime` with `EngineRuntime`/`EngineHandle` - `broadcast<DomainEvent>` for lifecycle events, `watch<EngineSnapshot>` for the current process list (with `SnapshotRevision` newtype counter), `mpsc<ControlCommand>` with `oneshot` replies for `Start`/`Stop`/`Restart`/`SendSignal`/`Shutdown` (+ label variants). `DomainEvent`, `EventKind` and `ProcessEventData` are serializable model types; `ProcessExitEvent` now carries `program_name`. `ProcessState` and `ProcessInfo` are serializable.
- `SupervisorStrategy` enum (`OneForOne`, `OneForAll`, `RestForOne`) - controls which processes are restarted when one process in a group crashes, following the Erlang OTP supervisor model
- `DependencyRef` enum (`Label(String)`, `Id(ProcessId)`) - declares start-order dependencies by label or process ID
- `ProcessState::Waiting` variant - processes queued but waiting for dependencies to become `Running`; `is_alive()` returns `true`
- `ProcessConfig.supervisor_strategy`, `ProcessConfig.depends_on`, `ProcessConfig.dependency_timeout_ms`, `ProcessConfig.cascade_stop` fields with builder support
- `ProcessManagerError::DependencyTimeout`, `DependencyNotFound`, `DependencyCycle` error variants
- `ProcessManager::start_with_deps()` - blocking API that waits for dependencies to become `Running` before returning
- `ProcessManager::dependents(id)` - returns process IDs that depend on the given process
- `ProcessManager::group_members(label)` - returns all process IDs with the given label
- DFS-based cycle detection in `start()` using a local `HashMap` snapshot
- Reaper loop Phase 5: checks `Waiting` processes, resolves label dependencies, spawns when all deps are `Running`, fail-fast on terminal dependencies, timeout if deps not ready
- Reaper loop Phase 6: monitors `Running` processes for terminal dependencies, fail-fast when a resolved dependency is removed or enters a terminal state
- Supervisor strategy cascade kill in reaper loop: `OneForAll` stops all group members, `RestForOne` stops crashed process and all with higher `spawn_sequence`
- `cascade_flag` on `Process` to prevent recursive cascade triggers
- Dependency-ordered restart: `perform_restart` transitions to `Waiting` if dependencies are not `Running`, ensuring ordered restart in `OneForAll`/`RestForOne`
- `waiting_since: Option<Instant>` on `Process` for dependency timeout tracking
- `spawn_sequence: u64` on `Process` for deterministic `RestForOne` ordering
- `resolved_deps: Vec<ProcessId>` on `Process` for persistent label binding
- Label binding semantics: resolved once at `start()` time, persists for dependent's lifetime, does not re-resolve to new processes with same label
- Book pages: `process/supervisor_strategies.md`, `process/dependencies.md`, `examples/supervisor_strategies.md`, `examples/dependencies.md`
- Integration tests for supervisor strategies, dependencies, cycle detection, fail-fast, label binding, cascade stop, and dependency-ordered restart (31 tests total)
- `ProcessState` enum with lifecycle states: `Starting`, `Running`, `Stopping`, `Stopped`, `Crashed`, `Restarting`, `Failed`
  - `ProcessState::is_alive()` - `true` for `Starting`, `Running`, `Waiting`, `Stopping`, `Restarting`
  - `ProcessState::is_terminated()` - `true` for `Stopped`, `Crashed`, `Failed`
  - `Default` (defaults to `Starting`), `Display` (lowercase string), `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`
- `RestartTrigger` enum (`CrashOnly`, `Always`) - controls when automatic restart is triggered
- `RestartPolicy` enum (`Immediate`, `Backoff(BackoffConfig)`) - controls restart strategy
- `BackoffConfig` struct (`initial_delay`, `multiplier`, `max_delay`, `max_restarts`, `min_uptime`) - exponential backoff configuration
- `RestartState` struct - internal state tracking for restart count, backoff timer, and stable uptime resets
- `ProcessConfig.restart_trigger` and `ProcessConfig.restart_policy` fields with builder support
- `ProcessManagerError::ProcessInRestartingState` error variant - returned by `send_signal()` when process is in `Restarting` state
- Automatic restart with exponential backoff and rate limiting in the reaper thread
- `ProcessId` preservation across restarts - `restart()` updates the process in-place instead of removing and re-inserting
- Spawn failure during automatic restart sets state to `Failed`, emits single `ProcessExitEvent`, and removes process
- `stop()` during `Restarting` state cancels backoff silently (no event, no signal)
- `restart()` during `Restarting` state cancels backoff and spawns immediately
- `spawn_internal()` helper method extracted from `start()` for reuse in `restart()`
- Book page for Restart Policy at `book/src/process/restart_policy.md`
- Integration tests for restart with backoff, rate limiting, `Restarting` state interactions, and `ProcessId` preservation
- Unit tests for `BackoffConfig`, `RestartState`, `RestartTrigger`, `RestartPolicy`
- `Process.state` field and `Process::state()` method - lazily updates state via non-blocking `try_wait()`
- `ProcessInfo.state` field - lifecycle state snapshot in `ProcessInfo`
- `ProcessExitEvent.state` field - lifecycle state at exit (`Stopped` or `Crashed`), derived from exit status by the reaper
- `ProcessExitEvent.exit_status` field - the `ExitStatus` of the exited process
- `ProcessManager::state(id)` - returns the current `ProcessState` for a process
- `ExitedProcess` internal struct for the reaper loop (replaces tuple-based collection)
- Book page for `ProcessState` at `book/src/process/state.md`
- Integration tests for `ProcessState` transitions: `Stopped` after normal exit, `Crashed` after failure, state in `ProcessInfo`, state in reaper exit events
- Unit tests for `ProcessState`: `Display`, `is_alive()`, `is_terminated()`, `Default`, equality, `Clone`/`Copy`
- `ProcessManager` for concurrent child process lifecycle management via `DashMap`
- `ProcessConfig` with `TypedBuilder` (command, args, env, working_dir, shell, forked, terminate_on_exit, kill_signal, restart_on_exit, stdio, socket)
- `Process` / `ProcessId` / `ProcessInfo` types for process handles and snapshots
- `ProcessExitEvent` emitted by the optional reaper thread on process exit
- `StdioConfig` enum (Inherit/Null/Piped) with reader threads for output capture
- `KillSignal` enum (Sigterm/Sigkill) with serde support for termination config
- `Signal` enum with 11 common Unix signals (SIGHUP, SIGINT, SIGQUIT, SIGTERM, SIGKILL, SIGUSR1, SIGUSR2, SIGWINCH, SIGSTOP, SIGCONT, SIGALRM) for general process control
- `ProcessManager::start(label, &config)` - Spawn a child process with label and config
- `ProcessManager::stop(id)` - Stop a process with configured kill signal and SIGKILL escalation
- `ProcessManager::stop_label(label)` - Stop all processes under a label
- `ProcessManager::stop_all()` - Stop all tracked processes
- `ProcessManager::send_signal(id, signal)` - Send an arbitrary signal to a process by ID without removing it from the manager
- `ProcessManager::send_signal_label(label, signal)` - Send a signal to all processes with a given label
- `ProcessManager::restart(id)` / `ProcessManager::restart_label(label)` - Restart processes preserving config and label
- `ProcessManager::with_reaper(poll_interval, sender)` - Construct with a reaper thread for exit notifications and zombie prevention
- Convenience getter methods: `is_forked`, `get_label`, `get_terminate_on_exit`, `is_running`, `get_pid`, `get_program_name`, `get_config`, `get_info`
- `From<KillSignal> for Signal` conversion
- `Socket`, `SocketBuilder`, `SocketManager` for Wayland socket management
- `Socket::path()` accessor (field made private)
- Serde support for `Socket`, `StdioConfig`, `ProcessConfig`, and `KillSignal`
- Crate-level rustdoc for both `process-manager` and `process-manager-socket`
- 7 examples: `basic_spawn`, `forked`, `reaper`, `restart`, `stop_escalation`, `wayland_socket`, `send_signal`
- `socket_basic` example for `process-manager-socket`
- Integration tests for process lifecycle, socket management, and TOCTOU concurrency safety
- Tests for `stop_label` / `stop_all` escalation timing and correctness
- mdBook documentation with architecture diagrams, type references, and usage examples
- CI workflows: build, test, clippy, audit, docs, book, MSRV, release, label management
- Run configurations for build, clippy, fmt, test, and update

### Changed

- `DependencyRef::Label` variant now holds `Label` instead of `String`
- `DepGraph` internal type uses `HashMap<Label, ...>` instead of `HashMap<String, ...>`
- All dependency resolution functions use `&Label` instead of `&str`
- Crates renamed from `smearor-wrot-process` / `smearor-wrot-socket` to `process-manager` / `process-manager-socket`
- Repository URL changed from `smearor/smearor-wrot-process-manager` to `smearor/process-manager`
- `Process::is_running()` now delegates to `state().is_alive()` instead of directly calling `try_wait()`
- `ProcessManager::stop()` and `stop_many()` now set `ProcessState::Stopping` before sending signals
- `ProcessManager::stop_many()` now sets `ProcessState::Failed` when re-inserting a process after `force_kill()` failure
- `ProcessManager::restart()` and `restart_label()` now set `ProcessState::Restarting` before stopping the old process
- `ProcessManager::restart()` now preserves `ProcessId` - updates the process in-place instead of removing and re-inserting
- `ProcessManager::stop()` during `Restarting` state cancels backoff silently (no signal, no event)
- `ProcessManager::send_signal()` returns `ProcessInRestartingState` error when process is in `Restarting` state
- `ProcessExitEvent.state` can now be `Failed` (in addition to `Stopped` and `Crashed`) when rate limit is exceeded or spawn fails during restart
- Reaper loop now handles automatic restart with exponential backoff, rate limiting, and stable uptime resets
- `ExitedProcess` struct updated to carry `restart_config` for in-place restart
- `ProcessManager::get_info()` now calls `state()` on the process before snapshotting to ensure the state is up-to-date
- `Process::state()` short-circuits for `Stopping`, `Restarting`, and terminated states without calling `try_wait()`
- Reaper loop now derives `ProcessState::Stopped` or `ProcessState::Crashed` from `exit_status.success()` and includes it in `ProcessExitEvent`
- `ProcessInfo` and `ProcessConfig` now derive `PartialEq` and `Eq`
- Reader threads are now joined early when the process exits (detected via `try_wait()` in reaper or during `stop()`), not only during `stop()`
- Book documentation updated: `process.md`, `exit_event.md`, `manager.md`, `reaper.md`, `index.md`, `architecture.md`, `introduction.md`, and all example pages now reference `ProcessState`
- Examples updated: `basic_spawn`, `reaper`, `send_signal`, `wayland_socket` now demonstrate `state()` and `event.state`
- Em dashes (`—`) replaced with hyphens (`-`) across book and changelog for consistency
- `Socket` field made private - use `path()`, `Deref`, or `AsRef` instead of accessing `.0` directly
- `SocketManager::register()` now uses `DashMap` entry API for atomic check-and-insert (TOCTOU fix)
- `ProcessManager::get()` is now `pub(crate)` - use `get_info()` for a `ProcessInfo` snapshot or the convenience getter methods instead
- `ProcessConfig` is no longer cloned per process - stored as `Arc<ProcessConfig>`
- Reader threads are now joined on process stop instead of being fire-and-forget
- `stop_many` stops multiple processes concurrently instead of sequentially
- `#[must_use]` applied to all public structs and enums
- Reorganized `kill_signal.rs` and `signal.rs` into a `signal/` directory module with `signal/mod.rs`, `signal/kill_signal.rs`, and `signal/signal.rs`
- `Process::send_signal()` now preserves the raw OS error code (uses `from_raw_os_error` instead of `Error::other`) so callers can detect ESRCH
- `ProcessManager::stop()` now handles ESRCH gracefully - if the process has already exited, it joins readers and returns `Ok(())` instead of erroring
- `KillSignal::to_signal()` renamed to `KillSignal::to_nix_signal()` for consistency with `Signal::to_nix_signal()`

### Removed

- `impl From<Label> for String` - removed to preserve newtype encapsulation; use `Label::as_str()`, `Label::into_inner()`, or `Display` instead

### Fixed

- Potential endless blocking when a process is in an unkillable state (e.g. state D / uninterruptible sleep) - `stop()` now handles this gracefully
- `Process::send_signal()` now uses `nix::Error::from_raw_os_error` consistently (was `Error::other` in some paths, losing the OS error code)
- Removed leftover no-ops in process management code
- TOCTOU race condition in `SocketManager::register()` (contains_key + insert was not atomic)
- Deadlock risk from exposing `ProcessManager::get()` - replaced with `get_info()` snapshot and dedicated getters
- Defensive fix if setting process group leader fails
- Error handling if reaper thread could not be created
- Removed dead error variant
- Removed unnecessary clone in `SocketBuilder::build_socket_path()`
- Removed unused dependency

### Distribution

### Infrastructure

- GitHub Actions CI with build, test, clippy, audit, docs, book, MSRV, release, and label management workflows
- Dependabot configuration with auto-approve-and-merge
- PR auto-assign and labeler configuration
- `.run/` configurations for IDE build, clippy, fmt, test, and update tasks
