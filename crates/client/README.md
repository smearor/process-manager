# process-manager-client

[![Rust Edition](https://img.shields.io/badge/rust-2024-f5b700.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[![License](https://img.shields.io/badge/license-MIT-89fc00.svg)](LICENSE.md)

Typed GraphQL client for the process-manager daemon.

## Overview

`ProcessManagerClient` covers the full GraphQL surface — queries,
mutations and the `processEvents` subscription — decoding responses
directly into `process-manager-model` types:

- cynic-generated operations, compile-time checked against the
  checked-in `schema.graphql`
- `graphql-transport-ws` subscriptions over `tokio-tungstenite`;
  `events()` reconnects with exponential backoff
- endpoint resolution: flag > `PROCESS_MANAGER_ENDPOINT` >
  `~/.config/process-manager/client.toml` > `http://127.0.0.1:7080/graphql`
- bearer token from `$XDG_RUNTIME_DIR/process-manager/auth.token`

## Usage

```rust,ignore
use process_manager_client::{Endpoint, ProcessEventsFilter, ProcessManagerClient};
use process_manager_model::{Label, StartProcessArgs};
use futures_lite::StreamExt;

let client = ProcessManagerClient::new(Endpoint::resolve(None))?;
let mut events = Box::pin(client.events(&ProcessEventsFilter::all()).await?);

let id = client.start_process(&Label::from("web"), &StartProcessArgs {
    command: "cargo".into(),
    ..Default::default()
}).await?;
```

## License

MIT
