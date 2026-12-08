# Client Library

`process-manager-client` is the typed GraphQL client —
`process-manager-cli` and `-gtk` build on it, and it's the dependency
your application takes for the full schema surface, typed end to end.

```toml
[dependencies]
process-manager-client = { git = "https://github.com/smearor/process-manager" }
process-manager-model  = { git = "https://github.com/smearor/process-manager" }
```

## Key properties

- **Compile-time checked documents**: `cynic` query fragments verify
  against `crates/graphql/schema.graphql` at build — no hand-written
  query strings, schema drift fails compilation.
- **Subscriptions** run `graphql-transport-ws` over a raw
  `tokio-tungstenite` socket (`ws/` module); the connection actor is
  spawned on the tokio runtime, so keepalives are answered between
  consumer polls.
- **No serde duplication**: responses deserialize directly into
  `process-manager-model` types — `ProcessInfo`, `ProcessEventData`,
  `ProcessId`.
- **Bounded**: connect and call timeouts are built in — a hung daemon
  surfaces as `ClientError::Http`, not a stuck await.

## Connect

```rust,ignore
use process_manager_client::Endpoint;
use process_manager_client::ProcessManagerClient;

let endpoint = Endpoint::resolve(None); // flag > env > client.toml > default
let client = ProcessManagerClient::new(endpoint)?;
```

`Endpoint::resolve(flag_value)` precedence:

1. `--endpoint` argument (callers pass their CLI flag through)
2. `PROCESS_MANAGER_ENDPOINT` environment variable
3. `~/.config/process-manager/client.toml`
4. built-in default `http://127.0.0.1:7080/graphql`

The bearer token loads from
`$XDG_RUNTIME_DIR/process-manager/auth.token` (`new`), an explicit
string (`with_token`) or nothing (`unauthenticated`, for
`auth.enabled = false` daemons).

## Layout

| Module | Content |
|--------|---------|
| `queries/` | `processes`, `process`, `allowed_commands`, `applications` |
| `mutations/` | `start_process`, `stop_process`, `restart_process`, `send_signal`, `shutdown` |
| `subscriptions/` | `process_events` (`event_stream` + `events`) |
| `ws/` | `graphql-transport-ws` connection, actor, subscribe-send tracking |
| `endpoint.rs` / `config.rs` / `token.rs` | resolution + `client.toml` + token loading |
| `selector.rs` / `event.rs` / `error.rs` | `ProcessSelector`, `ProcessEvent`, `ClientError` |

## Subscriptions

```rust,ignore
use futures_lite::StreamExt;
use process_manager_client::ProcessEventsFilter;

// reconnecting variant: exponential backoff 250 ms → 5 s after drops
let mut events = Box::pin(client.events(&ProcessEventsFilter::all()).await?);
// single-shot variant (one socket, ends on close)
let mut stream = Box::pin(client.event_stream(&ProcessEventsFilter::all()).await?);

while let Some(event) = events.next().await {
    // ProcessEvent::Domain { kind, data } | ProcessEvent::Lagged { skipped }
}
```

`subscribe` resolves only after the `subscribe` frame has been written
to the socket — a mutation fired right after subscribing can't overtake
the server-side registration and lose the first events. Server-side
registration still lags the frame by a scheduling tick (the protocol
has no per-op ack), so for absolutely-loss-free startup orderings,
issue a query first.

## Errors

`ClientError` covers the layers: `Http`/`Ws` transport, `Graphql`
(server `errors` with `extensions.code` preserved), `Subscription`/
`Protocol` stream faults, `Decode` payload mismatches, `FieldNotFound`,
`NoData`. Callers pattern-match the variant rather than parsing
messages.
