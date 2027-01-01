//! `value_parser` helpers - enum names resolve through their serde
//! wire names (the schema vocabulary: `SIGTERM`, `SIGNAL_SENT`,
//! `PIPED`, ...), case-insensitive, `-` treated as `_`; as a
//! fallback all underscores are stripped so `SIGUSR_1` still lands
//! on the schema's `SIGUSR1`.

use std::collections::BTreeMap;
use std::collections::HashMap;

use process_manager_client::model::EventKind;
use process_manager_client::model::KillSignal;
use process_manager_client::model::Signal;
use process_manager_client::model::StdioConfig;
use process_manager_client::rotation_model::AnimationKind;
use process_manager_client::rotation_model::FillStrategy;
use process_manager_client::theme_model::ColorScheme;
use process_manager_client::theme_model::NamedColors;
use process_manager_client::theme_model::StyleMode;
use process_manager_client::translucency_model::AnimationEasing;
use serde::de::DeserializeOwned;
use serde_json::Value;
use serde_json::json;
use smearor_commons_color::Alpha;
use smearor_commons_geometry::Rotation;
use smearor_commons_timing::Milliseconds;
use std::str::FromStr;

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

/// Parses `text` into a kebab-case serde enum (the contract
/// vocabulary: `cover`, `rotation-zoom`, `force-dark`, `ease-in-out`)
/// - normalized to lowercase with `_` treated as `-`.
fn by_kebab_name<T: DeserializeOwned>(text: &str) -> Result<T, String> {
    serde_json::from_value::<T>(json!(text.to_lowercase().replace('_', "-"))).map_err(|error| format!("unknown name '{text}': {error}"))
}

/// [`FillStrategy`] clap `value_parser`.
pub fn fill_strategy(text: &str) -> Result<FillStrategy, String> {
    by_kebab_name(text)
}

/// [`AnimationKind`] clap `value_parser`.
pub fn animation_kind(text: &str) -> Result<AnimationKind, String> {
    by_kebab_name(text)
}

/// [`ColorScheme`] clap `value_parser`.
pub fn color_scheme(text: &str) -> Result<ColorScheme, String> {
    by_kebab_name(text)
}

/// [`StyleMode`] clap `value_parser`.
pub fn style_mode(text: &str) -> Result<StyleMode, String> {
    by_kebab_name(text)
}

/// [`Alpha`] clap `value_parser` - the float parses, `Alpha::new`
/// clamps into `0.0..=1.0`.
pub fn alpha(text: &str) -> Result<Alpha, String> {
    text.parse::<f64>().map(Alpha::new).map_err(|error| format!("opacity '{text}': {error}"))
}

/// [`Rotation`] clap `value_parser` - the degree input parses,
/// `Rotation::from_degrees` snaps exact right angles.
pub fn rotation(text: &str) -> Result<Rotation, String> {
    text.parse::<f64>()
        .map(Rotation::from_degrees)
        .map_err(|error| format!("rotation '{text}': {error}"))
}

/// [`Milliseconds`] clap `value_parser` - bounded to the GraphQL
/// `Int` range, which carries the value on the wire.
pub fn milliseconds(text: &str) -> Result<Milliseconds, String> {
    let milliseconds = Milliseconds::from_str(text).map_err(|error| format!("milliseconds '{text}': {error}"))?;
    if milliseconds.as_u64() > i32::MAX as u64 {
        return Err(format!("milliseconds '{text}': exceeds the 32-bit wire maximum"));
    }
    Ok(milliseconds)
}

/// [`AnimationEasing`] clap `value_parser`.
pub fn animation_easing(text: &str) -> Result<AnimationEasing, String> {
    by_kebab_name(text)
}

/// Parses a `key=value` pair into a contract property: the key is a
/// camelCase variant name (`fillStrategy`, `animationSpeedMs`, ...)
/// and the value JSON first (`false`, `90`, `{"accent":"#f00"}`),
/// falling back to a bare string (`cover`).
pub fn contract_property<T: DeserializeOwned>(pair: &str) -> Result<T, String> {
    let (key, value) = pair.split_once('=').ok_or_else(|| format!("property '{pair}' is not KEY=VALUE"))?;
    serde_json::from_value(json!({ key: jsonish(value) })).map_err(|error| format!("property '{pair}': {error}"))
}

/// `value` as JSON when it parses (`true`, `42`, `0.5`, `{...}`),
/// else as a plain string.
fn jsonish(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or_else(|_| json!(text))
}

/// `NAME=COLOR` pairs into [`NamedColors`] (`accent=#dc0073 error=#f00`).
pub fn named_colors(pairs: &[String]) -> Result<NamedColors, String> {
    let map: BTreeMap<String, String> = pairs
        .iter()
        .map(|pair| {
            pair.split_once('=')
                .map(|(name, color)| (name.to_string(), color.to_string()))
                .ok_or_else(|| format!("color '{pair}' is not NAME=COLOR"))
        })
        .collect::<Result<_, _>>()?;
    Ok(NamedColors::from(map))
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
