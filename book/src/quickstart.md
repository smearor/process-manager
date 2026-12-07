# Quick Start

Get the daemon running and drive your first managed process — via the
CLI, then via the typed client library.

## Run the daemon

```bash
# from the workspace
cargo run -p process-managerd

# or once installed
process-managerd
```

On startup the daemon writes an ephemeral auth token to
`$XDG_RUNTIME_DIR/process-manager/auth.token` (mode `0600`) and binds:

| Surface | Default |
|---------|---------|
| GraphQL (HTTP + WS) | `127.0.0.1:7080` |
| MCP (streamable HTTP) | `127.0.0.1:7090` |
| D-Bus | `io.smearor.ProcessManager` on the session bus |

To run it under systemd instead: `process-managerd service install
--now` ([Daemon](daemon.md)).

## Drive it with the CLI

```bash
# spawn — prints the new process id
process-manager-cli start --label web --env RUST_LOG=debug -- cargo dev

# observe
process-manager-cli list
process-manager-cli show 1
process-manager-cli events          # follow the live event stream

# control
process-manager-cli signal SIGUSR_1 1
process-manager-cli restart 1
process-manager-cli stop --label web
```

Endpoint resolution is `--endpoint` > `PROCESS_MANAGER_ENDPOINT` >
`~/.config/process-manager/client.toml` > `http://127.0.0.1:7080/graphql`;
the token is read from the runtime-dir file automatically
([CLI](clients/cli.md)).

## Or with the client library

```toml
[dependencies]
process-manager-client = { git = "https://github.com/smearor/process-manager" }
process-manager-model  = { git = "https://github.com/smearor/process-manager" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

```rust,ignore
use process_manager_client::Endpoint;
use process_manager_client::ProcessManagerClient;
use process_manager_client::ProcessEventsFilter;
use process_manager_model::Label;
use process_manager_model::StartProcessArgs;
use futures_lite::StreamExt;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = ProcessManagerClient::new(Endpoint::resolve(None))?;
    let mut events = Box::pin(client.events(&ProcessEventsFilter::all()).await?);

    let id = client
        .start_process(&Label::from("web"), &StartProcessArgs {
            command: "cargo".into(),
            args: Some(vec!["dev".into()]),
            ..Default::default()
        })
        .await?;
    println!("spawned {id}");

    while let Some(event) = events.next().await {
        println!("{event:?}");
    }
    Ok(())
}
```

`events()` reconnects with backoff after transport drops; `event_stream()`
gives the single-shot variant ([Client Library](clients/library.md)).

## And the GTK overview

```bash
process-manager-gtk
```

A live `ColumnView` of every managed process — stop, restart, signal,
or spawn known programs through the start dialog
([GTK](clients/gtk.md)).

## Embedding instead?

If you don't want a daemon at all, `process-manager-engine` embeds the
same `ProcessManager` directly into your application — see the
[engine API](engine/index.md) and the [examples](examples.md).
