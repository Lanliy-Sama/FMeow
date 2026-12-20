//! Traffic and count formatting ported from `lib/common/num.dart` — the
//! dashboard figures must read identically (`fixed(1)` values, K/M compaction
//! pinned to English).

/// `NumExt.traffic`: divide by 1024 until below, one decimal.
pub fn traffic(bytes: f64) -> (String, &'static str) {
    let (value, unit) = traffic_units(bytes);
    (fixed(value, 1), unit)
}

/// `dashboardTraffic` in lib/views/dashboard/style.dart — the joined form
/// the dashboard and usage rows paint: value and unit in one string.
pub fn dashboard_traffic(bytes: f64) -> String {
    let (value, unit) = traffic(bytes);
    format!("{value} {unit}")
}

/// `NumExt.shortTraffic`: whole numbers, unit with a leading space.
pub fn short_traffic(bytes: f64) -> (String, &'static str) {
    let (value, unit) = traffic_units(bytes);
    (format!("{}", value as u64), unit)
}

fn traffic_units(bytes: f64) -> (f64, &'static str) {
    const UNITS: [&str; 6] = ["B", "KB", "MB", "GB", "TB", "PB"];
    let mut size = bytes;
    let mut index = 0;
    while size >= 1024.0 && index < UNITS.len() - 1 {
        size /= 1024.0;
        index += 1;
    }
    (size, UNITS[index])
}

/// `NumExt.fixed`: `decimals` places, trailing zeros trimmed.
pub fn fixed(value: f64, decimals: usize) -> String {
    let mut formatted = format!("{value:.decimals$}");
    if formatted.contains('.') {
        while formatted.ends_with('0') {
            formatted.pop();
        }
        if formatted.ends_with('.') {
            formatted.pop();
        }
    }
    formatted
}

/// `dashboardCount`: grouped digits until they outgrow a third of a phone's
/// width, then `compact` (English K/M, never 万).
pub fn dashboard_count(count: u64) -> String {
    if count < 100_000 {
        group_digits(count)
    } else {
        compact(count)
    }
}

/// `NumberFormat.compact(locale: 'en')`'s output for the sizes the dashboard
/// shows: 1.2K, 3.4M, 5.6B.
pub fn compact(value: u64) -> String {
    let (divided, suffix) = if value < 1_000 {
        return value.to_string();
    } else if value < 1_000_000 {
        (value as f64 / 1_000.0, "K")
    } else if value < 1_000_000_000 {
        (value as f64 / 1_000_000.0, "M")
    } else {
        (value as f64 / 1_000_000_000.0, "B")
    };
    let mut text = format!("{divided:.1}");
    if text.ends_with(".0") {
        text.truncate(text.len() - 2);
    }
    format!("{text}{suffix}")
}

fn group_digits(count: u64) -> String {
    let digits = count.to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    let first = digits.len() % 3;
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (index - first) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(ch);
    }
    grouped
}

/// `DashboardColors` delay thresholds in lib/ui/delay_color.dart: null hides,
/// negative errors, under 600 ms succeeds, past it warns.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DelayTone {
    Error,
    Success,
    Warning,
}

pub fn delay_tone(delay: Option<i32>) -> Option<DelayTone> {
    match delay {
        None => None,
        Some(d) if d < 0 => Some(DelayTone::Error),
        Some(d) if d < 600 => Some(DelayTone::Success),
        Some(_) => Some(DelayTone::Warning),
    }
}
