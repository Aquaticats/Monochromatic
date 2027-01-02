//! What:
//!     Turning one guest metrics reading and the host's create time into the run's usage.
//! Why:
//!     The summary,
//!     the advice and the record all read one combined usage.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! runUsageFromGuestMetrics({ machineCreateSeconds, reading });
//! ```

/// Import the command,
/// after-command and flush spans.
/// What:
///     `command_spans_of` splits one reading's uptimes into spans.
///     Its sibling is the raw uptime fields,
/// which the summary cannot print directly.
/// Why:
///     The usage reports the command time and the optional later spans separately.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// commandSpansOf({ ... });
/// ```
use crate::what_a_run_used_and_cost::command_spans::command_spans_of;
/// Import the parsed guest reading.
/// What:
///     `GuestMetricsReading` holds the fields one metrics text stated.
///     Its sibling is the raw metrics text,
/// which is parsed once before any arithmetic.
/// Why:
///     The usage combines a parsed reading with the host's create time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestMetricsReading } from './run-usage.ts';
/// ```
use crate::what_a_run_used_and_cost::guest_metrics_parsing::GuestMetricsReading;
/// Import the `/proc/stat` tick conversion.
/// What:
///     `busy_tick_seconds_of` turns busy and total ticks into processor seconds.
///     Its sibling is the cgroup microsecond reading,
/// which the guest may not have.
/// Why:
///     A guest without cgroup usage still reports its processor time from proc ticks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// busyTickSecondsOf({ ... });
/// ```
use crate::what_a_run_used_and_cost::guest_processor_ticks::busy_tick_seconds_of;
/// Import the memory-kill growth check.
/// What:
///     `memory_kills_of` answers how many kills the command added.
///     Its sibling is the raw counts,
/// which the guest may not have stated.
/// Why:
///     The usage carries the number of memory kills during the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// memoryKillsOf(reading);
/// ```
use crate::what_a_run_used_and_cost::memory_kill_counts::memory_kills_of;

/// Import the lenient stored-field readers and the record JSON traits.
/// What:
///     `as_number_or_zero` and `as_optional_number` answer zero or absent
///     for a stored field of the wrong kind;
///     `Serialize` and `Deserialize` spell the usage as the JSON object
///     a record file stores and read it back.
/// Why:
///     A stored usage with a mistyped field still reads,
///     as today's reader answers it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunUsage = { ... };
/// ```
use crate::what_a_run_used_and_cost::numbers::{
    as_number_or_zero,
    as_optional_number,
};
/// Import the JSON traits.
/// What:
///     `Serialize` and `Deserialize` carry the usage field names
///     for the record writer and reader from one definition.
/// Why:
///     The stored usage keeps today's field order
///     from the struct declaration order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunUsage = { ... };
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///     Centiseconds in one second,
///     the resolution the guest's peak carries.
/// Why:
///     The guest writes `highest_processors_centi` in hundredths of a processor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CENTISECONDS_PER_SECOND = 100;
/// ```
const CENTISECONDS_PER_SECOND: f64 = 100.0;

/// What:
///     Smallest measured wall time used to divide processor seconds.
/// Why:
///     A zero span must never divide by zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MINIMUM_MEASURED_SECONDS = 1e-9;
/// ```
const MINIMUM_MEASURED_SECONDS: f64 = 1e-9;

/// What:
///     One run's measured usage,
///     after the guest reading and host create time combine.
/// Why:
///     Every report line and the record read these same numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunUsage = { ... };
/// ```
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RunUsage {
    /// Seconds after the command ended and before the wrapper finished,
    /// when marked.
    #[serde(
        default,
        deserialize_with = "as_optional_number",
        skip_serializing_if = "Option::is_none"
    )]
    pub after_command_seconds: Option<f64>,
    /// Seconds flushing before a template save took,
    /// when marked.
    #[serde(
        default,
        deserialize_with = "as_optional_number",
        skip_serializing_if = "Option::is_none"
    )]
    pub sync_seconds: Option<f64>,
    /// Average processors busy over the guest's setup and command.
    #[serde(default, deserialize_with = "as_number_or_zero")]
    pub average_processors: f64,
    /// Seconds the guest spent checking out the commit,
    /// when marked.
    #[serde(
        default,
        deserialize_with = "as_optional_number",
        skip_serializing_if = "Option::is_none"
    )]
    pub checkout_seconds: Option<f64>,
    /// Seconds the caller's command ran.
    #[serde(default, deserialize_with = "as_number_or_zero")]
    pub command_seconds: f64,
    /// Processor seconds the guest's work used.
    #[serde(default, deserialize_with = "as_number_or_zero")]
    pub cpu_seconds: f64,
    /// Highest average processors busy over any minute window.
    #[serde(default, deserialize_with = "as_number_or_zero")]
    pub highest_processors: f64,
    /// Seconds the host spent asking for,
    /// booting and connecting to the machine.
    #[serde(default, deserialize_with = "as_number_or_zero")]
    pub machine_create_seconds: f64,
    /// Processes killed for memory while the command ran.
    #[serde(default, deserialize_with = "as_number_or_zero")]
    pub memory_kills: f64,
    /// Highest memory the guest held,
    /// in bytes.
    #[serde(default, deserialize_with = "as_number_or_zero")]
    pub peak_memory_bytes: f64,
    /// Seconds the machine took to be made and prepared before its command started.
    #[serde(default, deserialize_with = "as_number_or_zero")]
    pub setup_seconds: f64,
    /// Seconds the guest spent preparing its toolchain,
    /// when checkout was marked.
    #[serde(
        default,
        deserialize_with = "as_optional_number",
        skip_serializing_if = "Option::is_none"
    )]
    pub tools_seconds: Option<f64>,
}

/// What:
///     Combine one guest reading with the host's machine-create duration.
/// Why:
///     The guest knows its own spans and the host knows the create time before the guest started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runUsageFromGuestMetrics({ machineCreateSeconds, reading });
/// ```
pub fn run_usage_from_guest_metrics(
    reading: &GuestMetricsReading,
    machine_create_seconds: f64,
) -> RunUsage {
    // Guest script duration in seconds.
    let guest_seconds = reading.end_uptime_seconds - reading.start_uptime_seconds;
    // Guest uptime the caller's command started at, or the end when no mark came.
    let mark = reading
        .mark_uptime_seconds
        .unwrap_or(reading.end_uptime_seconds);
    // Seconds the guest spent from script start to checkout end, when marked.
    let checkout_seconds = reading.checkout_uptime_seconds.map(|checkout_mark| {
        return 0.0_f64.max(guest_seconds.min(checkout_mark - reading.start_uptime_seconds));
    });
    // Seconds the guest spent from checkout end to command start, when marked.
    let tools_seconds = reading.checkout_uptime_seconds.map(|checkout_mark| {
        return 0.0_f64.max(guest_seconds.min(mark - checkout_mark));
    });
    // Guest setup time from script start to the command's mark.
    let guest_setup_seconds = 0.0_f64.max(guest_seconds.min(mark - reading.start_uptime_seconds));
    // Command, after-command and flush spans the reading marks.
    let spans = command_spans_of(
        reading.command_end_uptime_seconds,
        reading.end_uptime_seconds,
        mark,
        reading.sync_end_uptime_seconds,
    );
    // Total setup: host create plus guest preparation.
    let setup_seconds = 0.0_f64.max(machine_create_seconds) + guest_setup_seconds;
    // Processor seconds from `/proc/stat` ticks when the reading has every piece.
    let busy_tick_seconds = match (
        reading.busy_start,
        reading.busy_end,
        reading.total_start,
        reading.total_end,
    ) {
        (Some(busy_start), Some(busy_end), Some(total_start), Some(total_end)) => {
            Some(busy_tick_seconds_of(
                busy_start,
                busy_end,
                reading.guest_cpu_count.unwrap_or(1.0),
                guest_seconds,
                total_start,
                total_end,
            ))
        }
        _other => None,
    };
    // Processor seconds the guest's work used: cgroup first, then proc ticks.
    let cpu_seconds = reading.cpu_seconds.or(busy_tick_seconds).unwrap_or(0.0);
    // Whole time the guest was alive, used to average the processors.
    let measured_seconds = if guest_seconds > 0.0 {
        guest_seconds
    } else {
        MINIMUM_MEASURED_SECONDS.max(setup_seconds + spans.command_seconds)
    };
    // Average processors busy over the guest's measured time.
    let average_processors = cpu_seconds / measured_seconds;
    // Highest average processors the guest sampled, in whole processors.
    let sampled_highest = reading.highest_processors_centi.unwrap_or(0.0) / CENTISECONDS_PER_SECOND;
    return RunUsage {
        setup_seconds,
        command_seconds: spans.command_seconds,
        after_command_seconds: spans.after_command_seconds,
        sync_seconds: spans.sync_seconds,
        cpu_seconds,
        average_processors,
        highest_processors: sampled_highest.max(average_processors),
        machine_create_seconds: 0.0_f64.max(machine_create_seconds),
        checkout_seconds,
        tools_seconds,
        peak_memory_bytes: 0.0_f64.max(reading.peak_memory_bytes.unwrap_or(0.0)),
        memory_kills: memory_kills_of(
            reading.memory_kill_count_start,
            reading.memory_kill_count_end,
        ),
    };
}
