//! What:
//!     Reading the guest metrics file into the fields it states.
//! Why:
//!     The guest writes raw kernel counts as key=value lines,
//!     and the host parses them once before any arithmetic.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! parseGuestMetrics(text);
//! ```

/// Import JavaScript's trim,
/// Number conversion and integer check.
/// What:
///     `trim_javascript`,
/// `parse_javascript_number` and `is_integer` follow ECMAScript's text rules.
///     Their siblings are Rust's `trim`,
/// `str::parse` and a truncation check,
/// which differ on several inputs.
/// Why:
///     The metrics reader must accept and reject the same field texts as today's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.trim(); Number(raw); Number.isInteger(value);
/// ```
use monochromatic_javascript_text::{
    is_integer,
    parse_javascript_number,
    trim_javascript,
};

/// Import the memory-kill count reader beside the parse.
/// What:
///     `MemoryKillCounts` and `memory_kill_counts_from_metrics` read the guest's kill counts.
///     Its sibling is reading those fields through the decimal map,
/// which rejects a count too large for a double differently.
/// Why:
///     The parse includes the kill counts the metrics text states.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// memoryKillCountsFromMetrics(text);
/// ```
use crate::what_a_run_used_and_cost::memory_kill_counts::{
    MemoryKillCounts,
    memory_kill_counts_from_metrics,
};

/// What:
///     Format version the guest writes on the first line of its metrics file.
/// Why:
///     Only a version-one file is read;
///     any other version is no reading at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GUEST_METRICS_VERSION = 1;
/// ```
pub const GUEST_METRICS_VERSION: f64 = 1.0;

/// What:
///     Microseconds in one second,
///     the unit `cpu.stat`'s `usage_usec` counts in.
/// Why:
///     The cgroup usage is written in microseconds and reported in seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MICROSECONDS_PER_SECOND = 1_000_000;
/// ```
const MICROSECONDS_PER_SECOND: f64 = 1_000_000.0;

/// What:
///     What one guest metrics file states,
///     after parsing.
/// Why:
///     Every arithmetic step reads these named fields rather than the raw text again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestMetricsReading = { ... };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct GuestMetricsReading {
    /// Guest uptime when the guest script started,
    /// in seconds.
    pub start_uptime_seconds: f64,
    /// Guest uptime when the caller's command started,
    /// when marked.
    pub mark_uptime_seconds: Option<f64>,
    /// Guest uptime right after the caller's command ended,
    /// when marked.
    pub command_end_uptime_seconds: Option<f64>,
    /// Guest uptime right after the flush before a template save ended,
    /// when marked.
    pub sync_end_uptime_seconds: Option<f64>,
    /// Guest uptime when checkout finished,
    /// when marked.
    pub checkout_uptime_seconds: Option<f64>,
    /// Guest uptime when the caller's command ended.
    pub end_uptime_seconds: f64,
    /// Processor seconds the guest's kernel counted,
    /// when counted.
    pub cpu_seconds: Option<f64>,
    /// Highest average processors in one minute the guest sampled,
    /// in hundredths.
    pub highest_processors_centi: Option<f64>,
    /// Peak memory bytes the guest reported.
    pub peak_memory_bytes: Option<f64>,
    /// Memory-kill count before the command ran.
    pub memory_kill_count_start: Option<f64>,
    /// Memory-kill count after the command ran.
    pub memory_kill_count_end: Option<f64>,
    /// Guest processor count `/proc/stat` listed.
    pub guest_cpu_count: Option<f64>,
    /// Busy processor ticks before the command ran.
    pub busy_start: Option<f64>,
    /// Busy processor ticks after the command ran.
    pub busy_end: Option<f64>,
    /// All processor ticks before the command ran.
    pub total_start: Option<f64>,
    /// All processor ticks after the command ran.
    pub total_end: Option<f64>,
}

/// What:
///     Values keyed by the field name before the first equals sign.
/// Why:
///     A later line of the same field replaces an earlier one,
///     as the TypeScript map does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// metricsMapOf(text);
/// ```
fn metrics_map_of(text: &str) -> std::collections::HashMap<String, String> {
    let mut values: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    for line in text.split('\n') {
        let Some(equals) = line.find('=') else {
            continue;
        };
        if equals == 0 {
            continue;
        }
        // Trimmed field name before the equals sign.
        let key = String::from(trim_javascript(&line[..equals]));
        // Trimmed field text after the equals sign.
        let value = String::from(trim_javascript(&line[equals + 1..]));
        values.insert(key, value);
    }
    return values;
}

/// What:
///     Read one decimal field,
///     answering nothing when absent,
///     empty or non-numeric.
/// Why:
///     JavaScript's `Number` accepts hex,
///     exponents and infinity,
///     so the check against a finite number follows ECMAScript's conversion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// decimalField({ map, name });
/// ```
fn decimal_field(
    map: &std::collections::HashMap<String, String>,
    name: &str,
) -> Option<f64> {
    let raw = map.get(name)?;
    if raw.is_empty() {
        return None;
    }
    let value = parse_javascript_number(raw.as_str());
    if value.is_finite() {
        return Some(value);
    }
    return None;
}

/// What:
///     Read one whole-number field,
///     answering nothing when absent or not an integer.
/// Why:
///     The guest writes whole counts into the whole-number fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// wholeField({ map, name });
/// ```
fn whole_field(
    map: &std::collections::HashMap<String, String>,
    name: &str,
) -> Option<f64> {
    let value = decimal_field(map, name)?;
    if is_integer(value) {
        return Some(value);
    }
    return None;
}

/// What:
///     Parse the metrics file a guest script wrote.
/// Why:
///     The report is built only when the text states a version-one reading with ordered uptimes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseGuestMetrics(text);
/// ```
pub fn parse_guest_metrics(text: &str) -> Option<GuestMetricsReading> {
    let map = metrics_map_of(text);
    if whole_field(&map, "version") != Some(GUEST_METRICS_VERSION) {
        return None;
    }
    let start_uptime_seconds = decimal_field(&map, "start_uptime")?;
    let end_uptime_seconds = decimal_field(&map, "end_uptime")?;
    if end_uptime_seconds < start_uptime_seconds {
        return None;
    }
    let mark_uptime_seconds = decimal_field(&map, "mark_uptime");
    let command_end_uptime_seconds = decimal_field(&map, "command_end_uptime");
    let sync_end_uptime_seconds = decimal_field(&map, "sync_end_uptime");
    let checkout_uptime_seconds = decimal_field(&map, "checkout_uptime");
    let usec_start = decimal_field(&map, "cpu_usage_usec_start");
    let usec_end = decimal_field(&map, "cpu_usage_usec_end");
    // Processor seconds from the control group, when both readings are ordered.
    let cpu_seconds = match (usec_start, usec_end) {
        (Some(start), Some(end)) if end >= start => Some((end - start) / MICROSECONDS_PER_SECOND),
        _other => None,
    };
    let highest_processors_centi = whole_field(&map, "highest_processors_centi");
    let peak_memory_bytes = whole_field(&map, "peak_memory_bytes");
    let busy_start = decimal_field(&map, "proc_busy_start");
    let busy_end = decimal_field(&map, "proc_busy_end");
    let guest_cpu_count = whole_field(&map, "proc_cpus");
    let total_start = decimal_field(&map, "proc_total_start");
    let total_end = decimal_field(&map, "proc_total_end");
    let kill_counts: MemoryKillCounts = memory_kill_counts_from_metrics(text);
    return Some(GuestMetricsReading {
        start_uptime_seconds,
        mark_uptime_seconds,
        command_end_uptime_seconds,
        sync_end_uptime_seconds,
        checkout_uptime_seconds,
        end_uptime_seconds,
        cpu_seconds,
        highest_processors_centi,
        peak_memory_bytes,
        memory_kill_count_start: kill_counts.memory_kill_count_start,
        memory_kill_count_end: kill_counts.memory_kill_count_end,
        guest_cpu_count,
        busy_start,
        busy_end,
        total_start,
        total_end,
    });
}
