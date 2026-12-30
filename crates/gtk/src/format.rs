//! Display formatting helpers.

use std::time::Duration;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;

/// Uptime text for `spawned_at` epoch-millis: `42s`, `3m 12s`,
/// `1h 05m`, `-` when unknown or the clock runs backwards.
pub fn uptime(spawned_at: Option<u64>) -> String {
    let elapsed = spawned_at
        .and_then(|millis| {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .ok()
                .and_then(|now| now.as_millis().checked_sub(millis as u128))
        })
        .map(|millis| Duration::from_millis(millis as u64));
    match elapsed {
        Some(d) if d >= Duration::from_secs(3600) => format!("{}h {:02}m", d.as_secs() / 3600, (d.as_secs() % 3600) / 60),
        Some(d) if d >= Duration::from_secs(60) => format!("{}m {:02}s", d.as_secs() / 60, d.as_secs() % 60),
        Some(d) => format!("{}s", d.as_secs()),
        None => "-".to_string(),
    }
}

/// CPU-percentage text: `7%`, `123%` (multi-core processes exceed
/// 100), `-` before the first delta sample.
pub fn percent(cpu_percent: Option<f64>) -> String {
    cpu_percent.map_or_else(|| "-".to_string(), |percent| format!("{percent:.0}%"))
}

/// Byte-count text: `512 B`, `4.2 MiB`, `1.1 GiB`, `-` without a
/// sample.
pub fn bytes(bytes: Option<u64>) -> String {
    const UNITS: [&str; 4] = ["B", "KiB", "MiB", "GiB"];
    let Some(bytes) = bytes else { return "-".to_string() };
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}
