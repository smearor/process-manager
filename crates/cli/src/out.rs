//! Output helpers - `--json` emits the typed payload verbatim (the
//! model's camelCase serde shape, identical to the GraphQL response);
//! otherwise rows render as a `tabled` table or `lines` closure.

use process_manager_client::ProcessEvent;
use serde::Serialize;
use serde_json::Value;
use serde_json::json;
use tabled::builder::Builder;
use tabled::settings::Style;

use crate::parse;

/// Prints `value` pretty-JSON when `json` is set, else hands it to the
/// `lines` formatter for a compact textual form.
pub fn emit<T: Serialize>(json: bool, value: &T, lines: impl Fn(&T)) {
    if json {
        println!("{}", serde_json::to_string_pretty(value).unwrap_or_default());
    } else {
        lines(value);
    }
}

/// Prints a `tabled` table of `headers` + `row(item)` mappings -
/// `--json` bypasses rendering and prints the typed list.
pub fn emit_table<T: Serialize>(json: bool, value: &[T], headers: &[&str], row: impl Fn(&T) -> Vec<String>) {
    if json {
        println!("{}", serde_json::to_string_pretty(value).unwrap_or_default());
        return;
    }
    let mut builder = Builder::new();
    builder.push_record(headers.iter().copied());
    for item in value {
        builder.push_record(row(item));
    }
    let mut table = builder.build();
    table.with(Style::rounded());
    println!("{table}");
}

/// A single event line for `events` follow mode:
/// `SPAWNED id=3 label=web pid=42 state=RUNNING` (+ exit/signal bits).
pub fn event_line(event: &ProcessEvent) -> String {
    match event {
        ProcessEvent::Domain { kind, data, .. } => {
            let mut parts = vec![
                parse::wire_name(kind),
                format!("id={}", data.id.raw()),
                format!("label={}", data.label.as_str()),
                format!("pid={}", data.pid),
                format!("state={}", parse::wire_name(&data.state)),
            ];
            if let Some(exit_code) = &data.exit_code {
                parts.push(format!("exit={}", exit_code.raw()));
            }
            if let Some(exit_signal) = &data.exit_signal {
                parts.push(format!("exit_signal={}", exit_signal.raw()));
            }
            if let Some(signal) = &data.signal {
                parts.push(format!("signal={}", parse::wire_name(signal)));
            }
            parts.join(" ")
        }
        ProcessEvent::Lagged { skipped } => format!("LAGGED skipped={skipped}"),
    }
}

/// The JSON form of an event for `--json` follow mode (NDJSON):
/// `{"kind":..,"data":{..}}` or `{"kind":"LAGGED","skipped":n}`.
pub fn event_json(event: &ProcessEvent) -> Value {
    match event {
        ProcessEvent::Domain { kind, data, .. } => json!({ "kind": kind, "data": data }),
        ProcessEvent::Lagged { skipped } => json!({ "kind": "LAGGED", "skipped": skipped }),
    }
}
