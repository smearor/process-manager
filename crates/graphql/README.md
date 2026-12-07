# process-manager-graphql

[![Rust Edition](https://img.shields.io/badge/rust-2024-f5b700.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[![License](https://img.shields.io/badge/license-MIT-89fc00.svg)](LICENSE.md)

GraphQL interface for the process-manager daemon — axum +
async-graphql, queries/mutations over HTTP and the `processEvents`
subscription over `graphql-transport-ws`.

## Overview

- **Queries**: `processes`, `process(id | label)`, `allowedCommands`
- **Mutations**: `startProcess`, `stopProcess`, `restartProcess`,
  `sendSignal`, `shutdown` — dispatched as `ControlCommand`s through
  the `EngineHandle`
- **Subscription**: `processEvents(kinds, label)` streams
  `DomainEvent`s, translating broadcast drops into a synthetic
  `LAGGED` notice
- `schema.graphql` is checked in; a snapshot test keeps code and
  schema in sync (`export_schema` regenerates it)
- Bearer auth on HTTP (`Authorization: Bearer`) and on the WS
  handshake (`connection_init` `authToken`); `security.remote_mutation`
  enforced per mutation

## License

MIT
