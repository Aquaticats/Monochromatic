//! What:
//!  Readers for the two timestamped files a rented gate writes:
//!  its log lines and its machine samples.
//! Why:
//!  The timeline and summary need the machine's clock,
//!  memory readings and container names,
//!  and a line no producer could have stamped must be dropped rather than placed at the start.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { timedLinesOf, machineSamplesOf } from './native-rented-gate-log-lines.ts';
//! ```

/// What:
///  `epoch_milliseconds_of` parses a validated digit run into JavaScript milliseconds.
/// Why:
///  The log and sample lines both carry an epoch second that becomes milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { epoch_milliseconds_of } from './rented_options_javascript_text.rs';
/// ```
use git_policy_rented_try::rented_options_javascript_text::{
    epoch_milliseconds_of,
    is_ascii_digits,
    parse_digit_run_as_number,
};
/// Import the trim of both ends as JavaScript does it.
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;

/// What:
///  `TimedLine` is one stamped gate log line with its machine clock and its text.
/// Why:
///  Every timeline and summary reader works on the parsed clock and text instead of raw lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TimedLine = { readonly atMilliseconds: number; readonly text: string };
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct TimedLine {
    /// What:
    ///  `at_milliseconds: f64` is the machine's epoch second multiplied by one thousand.
    /// Why:
    ///  JavaScript numbers are binary64 and the recorded fixtures compare their exact decimal values.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly atMilliseconds: number;
    /// ```
    pub at_milliseconds: f64,
    /// What:
    ///  `text: String` is the line without its timestamp and without its newline.
    /// Why:
    ///  The summary prints the line and matches its marks.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly text: string;
    /// ```
    pub text: String,
}

/// What:
///  `MachineSample` is one sample line's clock,
///  optional memory reading and container names.
/// Why:
///  The timeline reads container lives and the highest memory reading from these records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MachineSample = { readonly atMilliseconds: number; readonly usedMib?: number; readonly containers: readonly string[] };
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct MachineSample {
    /// What:
    ///  `at_milliseconds: f64` is the machine's clock at this sample.
    /// Why:
    ///  Container stages and memory peaks are compared on the machine's clock.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly atMilliseconds: number;
    /// ```
    pub at_milliseconds: f64,
    /// What:
    ///  `used_mib: Option<f64>` is the memory in use in MiB when the sample carried a digit reading.
    /// Why:
    ///  `Option` keeps an absent reading separate from zero MiB in use.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly usedMib?: number;
    /// ```
    pub used_mib: Option<f64>,
    /// What:
    ///  `containers: Vec<String>` holds the non-empty names `podman ps` printed at that second.
    /// Why:
    ///  Container lifetimes are read from these names by suffix.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly containers: readonly string[];
    /// ```
    pub containers: Vec<String>,
}

/// What:
///  `stamped_line_of` parses one log line into a clock and text when its first word is digits.
/// Why:
///  A line with no stamp or a non-digit first word belongs to no producer and is dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stampedLineOf(line: string): TimedLine | undefined {
///   const at = line.indexOf(' ');
///   if (at <= 0) return undefined;
///   const stamp = line.slice(0, at);
///   if (!isEpochSeconds(stamp)) return undefined;
///   return { atMilliseconds: Number(stamp) * 1000, text: line.slice(at + 1) };
/// }
/// ```
fn stamped_line_of(line: &str) -> Option<TimedLine> {
    // What: `find(' ')` returns the byte index where the first space appears, or `None`.
    // Why:  the separator divides the digit stamp from the rest of the line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = line.indexOf(' ');
    // ```
    let separator_at: usize = line.find(' ')?;
    if separator_at == 0 {
        return None;
    }
    // What: `&line[..separator_at]` borrows the stamp slice before the space.
    // Why:  only that slice is validated as digits and converted to a number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stamp = line.slice(0, at);
    // ```
    let stamp: &str = &line[..separator_at];
    if !is_ascii_digits(stamp) {
        return None;
    }
    // What: `&line[separator_at + 1..]` borrows the text after the single space.
    // Why:  a space is one ASCII byte, so adding one moves past it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = line.slice(at + 1);
    // ```
    let text: &str = &line[separator_at + 1..];
    return Some(TimedLine {
        at_milliseconds: epoch_milliseconds_of(stamp),
        text: text.to_string(),
    });
}

/// What:
///  `timed_lines_of` reads every stamped line of one gate log in order.
/// Why:
///  The timeline and gate summary consume only lines a real producer could have stamped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function timedLinesOf({ text }) {
///   return text.split('\n').map(stampedLineOf).filter((line) => line !== undefined);
/// }
/// ```
pub fn timed_lines_of(text: &str) -> Vec<TimedLine> {
    let mut lines: Vec<TimedLine> = Vec::new();
    for line in text.split('\n') {
        // What: `if let Some(...)` unwraps a stamped line and drops an unstamped one.
        // Why:  the map-filter pair in TypeScript keeps only stamped lines.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stamped = stampedLineOf(line);
        // if (stamped !== undefined) lines.push(stamped);
        // ```
        if let Some(stamped) = stamped_line_of(line) {
            lines.push(stamped);
        }
    }
    return lines;
}

/// What:
///  `machine_sample_of` parses one samples line into its clock,
///  optional memory and container names.
/// Why:
///  The producer writes three space-separated columns and the reader drops any line whose clock is not digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function machineSampleOf(line: string): MachineSample | undefined {
///   const columns = line.trim().split(' ');
///   if (!isEpochSeconds(columns[0] ?? '')) return undefined;
///   const used = columns[1] ?? '';
///   return {
///     atMilliseconds: Number(columns[0]) * 1000,
///     ...(isEpochSeconds(used) ? { usedMib: Number(used) } : {}),
///     containers: (columns[2] ?? '').split(',').filter((name) => name.length > 0),
///   };
/// }
/// ```
fn machine_sample_of(line: &str) -> Option<MachineSample> {
    // What: `trim_javascript_whitespace(line)` borrows the line without JavaScript whitespace at its ends.
    // Why:  the TypeScript reader trims before splitting columns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trimmed = line.trim();
    // ```
    let trimmed: &str = trim_javascript_whitespace(line);
    let mut columns: std::str::Split<'_, char> = trimmed.split(' ');
    // What: `columns.next()` yields the first column or `None`.
    // Why:  the timestamp is the first column and an absent one is no clock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stamp = columns[0] ?? '';
    // ```
    let stamp: &str = columns.next().unwrap_or_default();
    if !is_ascii_digits(stamp) {
        return None;
    }
    // What: `columns.next()` yields the optional memory column.
    // Why:  a failed `/proc/meminfo` read leaves the column empty or absent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const used = columns[1] ?? '';
    // ```
    let used: &str = columns.next().unwrap_or_default();
    // What: `Option::map` converts the digit reading into a parsed MiB value.
    // Why:  a non-digit or absent memory column stays `None`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const usedMib = isEpochSeconds(used) ? Number(used) : undefined;
    // ```
    let used_mib: Option<f64> = if is_ascii_digits(used) {
        Some(parse_digit_run_as_number(used))
    } else {
        None
    };
    // What: `columns.next().unwrap_or("")` reads the container column before splitting on commas.
    // Why:  names are comma-separated and empty columns are dropped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const containerColumn = columns[2] ?? '';
    // ```
    let container_column: &str = columns.next().unwrap_or_default();
    let mut containers: Vec<String> = Vec::new();
    for name in container_column.split(',') {
        if !name.is_empty() {
            containers.push(name.to_string());
        }
    }
    return Some(MachineSample {
        at_milliseconds: epoch_milliseconds_of(stamp),
        used_mib,
        containers,
    });
}

/// What:
///  `machine_samples_of` reads every stamped sample line of one samples file in order.
/// Why:
///  The timeline and memory peak take their records from this reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function machineSamplesOf({ text }) {
///   return text.split('\n').map(machineSampleOf).filter((sample) => sample !== undefined);
/// }
/// ```
pub fn machine_samples_of(text: &str) -> Vec<MachineSample> {
    let mut samples: Vec<MachineSample> = Vec::new();
    for line in text.split('\n') {
        // What: `if let Some(...)` keeps only lines that carried a valid clock.
        // Why:  the TypeScript map-filter pair drops unsampled lines.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sample = machineSampleOf(line);
        // if (sample !== undefined) samples.push(sample);
        // ```
        if let Some(sample) = machine_sample_of(line) {
            samples.push(sample);
        }
    }
    return samples;
}
