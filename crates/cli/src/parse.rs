//! `value_parser` helpers - enum names resolve through their serde
//! wire names (the schema vocabulary: `SIGTERM`, `SIGNAL_SENT`,
//! `PIPED`, ...), case-insensitive, `-` treated as `_`; as a
//! fallback all underscores are stripped so `SIGUSR_1` still lands
//! on the schema's `SIGUSR1`.

use std::collections::HashMap;

use process_manager_client::model::EventKind;
use process_manager_client::model::KillSignal;
use process_manager_client::model::Signal;
use process_manager_client::model::StdioConfig;
use serde::de::DeserializeOwned;
use serde_json::Value;
use serde_json::json;

/// Parses `text` into a serde-renamed enum: normalized to
/// `SCREAMING_SNAKE` first, then a bare fallback with all `_`
/// stripped, then a digit-boundary variant (`SIGUSR1`→`SIGUSR_1`)
/// covering the schema's letter/digit split.
fn by_wire_name<T: DeserializeOwned>(text: &str) -> Result<T, String> {
    let normalized = text.to_uppercase().replace('-', "_");
    let bare = normalized.replace('_', "");
    serde_json::from_value::<T>(json!(normalized))
        .or_else(|_| serde_json::from_value::<T>(json!(bare.clone())))
        .or_else(|_| serde_json::from_value::<T>(json!(digit_boundaries(&bare))))
        .map_err(|error| format!("unknown name '{text}': {error}"))
}

/// Inserts `_` between a letter and a following digit
/// (`SIGUSR1`→`SIGUSR_1`).
fn digit_boundaries(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    let mut prev_alpha = false;
    for ch in text.chars() {
        if prev_alpha && ch.is_ascii_digit() {
            out.push('_');
        }
        prev_alpha = ch.is_ascii_alphabetic();
        out.push(ch);
    }
    out
}

/// [`Signal`] clap `value_parser`.
pub fn signal(text: &str) -> Result<Signal, String> {
    by_wire_name(text)
}

/// [`KillSignal`] clap `value_parser`.
pub fn kill_signal(text: &str) -> Result<KillSignal, String> {
    by_wire_name(text)
}

/// [`EventKind`] clap `value_parser`.
pub fn event_kind(text: &str) -> Result<EventKind, String> {
    by_wire_name(text)
}

/// [`StdioConfig`] clap `value_parser`.
pub fn stdio(text: &str) -> Result<StdioConfig, String> {
    by_wire_name(text)
}

/// `KEY=VALUE` env pair for `start --env`.
pub fn env_pair(text: &str) -> Result<(String, String), String> {
    text.split_once('=')
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .ok_or_else(|| format!("env '{text}' is not KEY=VALUE"))
}

/// Collects `--env` pairs into the map shape [`crate`]'s args use.
pub fn env_map(pairs: &[(String, String)]) -> Option<HashMap<String, String>> {
    (!pairs.is_empty()).then(|| pairs.iter().cloned().collect())
}

/// The wire name of a serde enum value (`Signal::Sigterm` →
/// `"SIGTERM"`), for human-facing output columns.
pub fn wire_name<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_else(|| serde_json::to_string(&Value::Null).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Schema names land; casing, dashes and stray underscores are
    /// normalized away.
    #[test]
    fn wire_names_parse() {
        assert_eq!(signal("SIGTERM"), Ok(Signal::Sigterm));
        assert_eq!(signal("sigterm"), Ok(Signal::Sigterm));
        assert_eq!(signal("sig-term"), Ok(Signal::Sigterm));
        assert_eq!(event_kind("signal_sent"), Ok(EventKind::SignalSent));
        assert_eq!(event_kind("HEALTH-CHECK-FAILED"), Ok(EventKind::HealthCheckFailed));
        assert_eq!(stdio("null"), Ok(StdioConfig::Null));
        assert!(signal("SIGHUP2").is_err());
        assert_eq!(env_pair("A=1=2"), Ok(("A".into(), "1=2".into())));
        assert!(env_pair("A").is_err());
    }
}
