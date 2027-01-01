//! What:
//!  The sentences a check prints when its own scope's task,
//!  memory or CPU bound is what failed it.
//! Why:
//!  A check refused a fork or killed for memory reports the same way a failing test does,
//!  and nothing in that report names the bound;
//!  these lines name the bound and the option that raises it.
//!  A refused fork and a memory kill are hard events and are reported for either status;
//!  CPU throttling is reported only for a check that did not pass.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! boundLinesOf({ task, accounting, passed })
//! ```

/// Import the scope reading type and its not-read variant.
use crate::scope_accounting_cgroup_reader::{
    ScopeAccountingRead,
    ScopeAccountingSample,
};

/// Bytes in one gibibyte,
/// the unit a memory bound is stated in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytesPerGibibyte = 1_073_741_824;
/// ```
pub const BYTES_PER_GIBIBYTE: u64 = 1_073_741_824;
/// Bytes in one mebibyte,
/// the unit a peak memory charge is stated in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytesPerMebibyte = 1_048_576;
/// ```
pub const BYTES_PER_MEBIBYTE: u64 = 1_048_576;
/// How much longer tasks must wait for the CPU quota than they ran before the quota is called the bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const throttledTimePerCpuTimeThatSaysTheQuotaBound = 2;
/// ```
pub const THROTTLED_TIME_PER_CPU_TIME_THAT_SAYS_THE_QUOTA_BOUND: u64 = 2;

/// The result of asking for one optional bound line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BoundLine = string | typeof NO_SCOPE_BOUND
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BoundLine {
    /// The bound did not fail the check,
    /// so there is no sentence.
    NoBound,
    /// The sentence ending in a full stop,
    /// which names the bound that failed the check and the option that raises it.
    Line(
        /// The sentence text itself,
        /// ending in a full stop so the summary can join sentences without adding one.
        String,
    ),
}

/// The punctuation separating thousands in an English number format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const thousandsSeparator = ',';
/// ```
const THOUSANDS_SEPARATOR: char = ',';

/// Format a count with its singular or plural words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function countedText({ count, singular, plural }): string
/// ```
pub fn counted_text(
    count: i64,
    singular: &str,
    plural: &str,
) -> String {
    if count == 1 {
        return format!("1 {singular}");
    }
    return format!("{count} {plural}");
}

/// Insert commas between groups of three digits in a whole-number text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// number.toLocaleString('en-US', { useGrouping: true, maximumFractionDigits: 0 })
/// ```
fn grouped_whole_number(text: &str) -> String {
    let mut grouped: String = String::new();
    let characters: Vec<char> = text.chars().collect();
    for (index, character) in characters.iter().enumerate() {
        let digits_after: usize = characters.len() - index - 1;
        grouped.push(*character);
        if digits_after > 0 && digits_after % 3 == 0 {
            grouped.push(THOUSANDS_SEPARATOR);
        }
    }
    return grouped;
}

/// Format the ratio of two positive whole numbers to one decimal place with thousands separators.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Intl.NumberFormat('en-US', { minimumFractionDigits: 1, maximumFractionDigits: 1 }).format(numerator / denominator)
/// ```
fn one_decimal_format(
    numerator: u128,
    denominator: u128,
) -> String {
    // Ten times the value in tenths, rounded half away from zero for a non-negative ratio.
    let scaled: u128 = numerator.saturating_mul(10);
    let mut tenths: u128 = scaled / denominator;
    let remainder: u128 = scaled % denominator;
    if remainder.saturating_mul(2) >= denominator {
        tenths += 1;
    }
    let whole: u128 = tenths / 10;
    let fraction: u128 = tenths % 10;
    let whole_text: String = grouped_whole_number(format!("{whole}").as_str());
    return format!("{whole_text}.{fraction}");
}

/// Format a byte figure as the MiB a peak is stated in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mibText(bytes: number): string
/// ```
pub fn mib_text(bytes: u64) -> String {
    return one_decimal_format(bytes as u128, BYTES_PER_MEBIBYTE as u128);
}

/// Format a byte figure as the GiB a memory bound is stated in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gibText(bytes: number): string
/// ```
pub fn gib_text(bytes: u64) -> String {
    return one_decimal_format(bytes as u128, BYTES_PER_GIBIBYTE as u128);
}

/// The sentence naming forks the task bound refused,
/// when it refused any.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusedForkLine({ task, sample }): string | typeof NO_SCOPE_BOUND
/// ```
pub fn refused_fork_line(
    task: &str,
    sample: &ScopeAccountingSample,
) -> BoundLine {
    let refused: u64 = match sample.pids_events.get("max") {
        Some(value) => *value,
        None => 0,
    };
    if refused == 0 {
        return BoundLine::NoBound;
    }
    let bound: String = match sample.pids_max {
        Some(maximum) => format!("its {maximum}-task bound"),
        None => String::from("its task bound"),
    };
    let peak: String = match sample.pids_peak {
        Some(highest) => format!(", and held {highest} tasks at its highest"),
        None => String::new(),
    };
    let counted: String = counted_text(refused as i64, "refused fork", "refused forks");
    return BoundLine::Line(format!(
        "{task}: its scope counted {counted} at {bound}{peak}. That is the bound and not a failing test: raise it with --unit-tasks-max <count> after the native:ts-checks task name."
    ));
}

/// The sentence naming out-of-memory kills,
/// when the memory bound caused any.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function memoryKillLine({ task, sample }): string | typeof NO_SCOPE_BOUND
/// ```
pub fn memory_kill_line(
    task: &str,
    sample: &ScopeAccountingSample,
) -> BoundLine {
    let kills: u64 = match sample.memory_events.get("oom_kill") {
        Some(value) => *value,
        None => 0,
    };
    if kills == 0 {
        return BoundLine::NoBound;
    }
    let bound: String = match sample.memory_max_bytes {
        Some(maximum) => format!("the {} GiB memory bound it was given", gib_text(maximum)),
        None => String::from("its memory bound"),
    };
    let peak: String = match sample.memory_peak_bytes {
        Some(highest) => format!(", with a peak of {} MiB", mib_text(highest)),
        None => String::new(),
    };
    let counted: String = counted_text(kills as i64, "out-of-memory kill", "out-of-memory kills");
    return BoundLine::Line(format!(
        "{task}: its scope was killed for memory: its cgroup counted {counted} at {bound}{peak}. That is the bound and not a failing test: raise it with --unit-memory-max <size> after the native:ts-checks task name."
    ));
}

/// The CPU quota a scope carried as a percentage,
/// or the words for a quota the kernel wrote no usable figure for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quotaText({ sample }): string
/// ```
fn quota_text(sample: &ScopeAccountingSample) -> String {
    let quota: u64 = match sample.cpu_quota_microseconds {
        Some(value) => value,
        None => return String::from("its CPU quota"),
    };
    let period: u64 = match sample.cpu_period_microseconds {
        Some(value) => value,
        None => return String::from("its CPU quota"),
    };
    if period == 0 {
        return String::from("its CPU quota");
    }
    let percentage: f64 = (100.0 * (quota as f64 / period as f64)).round();
    return format!("its {percentage}% CPU quota");
}

/// The sentence naming CPU throttling for a failed check,
/// when its tasks waited at least twice as long as they ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function throttledLine({ task, sample, passed }): string | typeof NO_SCOPE_BOUND
/// ```
pub fn throttled_line(
    task: &str,
    sample: &ScopeAccountingSample,
    passed: bool,
) -> BoundLine {
    let used: u64 = match sample.cpu_stat.get("usage_usec") {
        Some(value) => *value,
        None => 0,
    };
    let waited: u64 = match sample.cpu_stat.get("throttled_usec") {
        Some(value) => *value,
        None => 0,
    };
    let threshold: u128 =
        (used as u128) * (THROTTLED_TIME_PER_CPU_TIME_THAT_SAYS_THE_QUOTA_BOUND as u128);
    if passed || used == 0 || (waited as u128) < threshold {
        return BoundLine::NoBound;
    }
    let times: String = one_decimal_format(waited as u128, used as u128);
    let periods: Option<u64> = sample.cpu_stat.get("nr_periods").copied();
    let held_in: String = match (sample.cpu_stat.get("nr_throttled"), periods) {
        (Some(throttled), Some(total)) => {
            format!(", in {throttled} of its {total} periods")
        }
        _ => String::new(),
    };
    let quota: String = quota_text(sample);
    return BoundLine::Line(format!(
        "{task}: its scope's tasks spent {times} times as long waiting for {quota} as they spent running{held_in} (throttled_usec {waited} against usage_usec {used}). That is the bound and not a failing test: raise it with --unit-cpu-quota <value> after the native:ts-checks task name."
    ));
}

/// Every bound line one check prints,
/// in the order a refused fork,
/// a memory kill and CPU throttling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function boundLinesOf({ task, accounting, passed }): string[]
/// ```
pub fn bound_lines_of(
    task: &str,
    accounting: &ScopeAccountingRead,
    passed: bool,
) -> Vec<String> {
    let sample: &ScopeAccountingSample = match accounting {
        ScopeAccountingRead::NotRead => return Vec::new(),
        ScopeAccountingRead::Sample(found) => found.as_ref(),
    };
    let mut lines: Vec<String> = Vec::new();
    for candidate in [
        refused_fork_line(task, sample),
        memory_kill_line(task, sample),
        throttled_line(task, sample, passed),
    ] {
        if let BoundLine::Line(line) = candidate {
            lines.push(line);
        }
    }
    return lines;
}

/// Sidecar tests for captured bound-line cases.
#[cfg(test)]
#[path = "scope_accounting_bound_lines_tests.rs"]
mod tests;
