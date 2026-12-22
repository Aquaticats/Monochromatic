//! Log page lines,
//! memory sample lines and peak memory from samples.

use crate::guest_script_script_text::shell_quote;
use crate::remote_machine_layout::RENTED_MEMORY_SAMPLES_FILE;
use crate::rented_options_javascript_text::{
    parse_javascript_number, safe_integer_of, trim_javascript_whitespace,
};
use crate::rented_options_timeline::MemoryPeak;

/// The marker printed after a log page so mvm's trailing newline strip keeps a page end.
pub const PAGE_END_MARKER: &str = "RENTED-MACHINE-PAGE-END";

/// Most lines one log page asks for.
pub const FOLLOW_PAGE_LINES: u64 = 4_000;

/// Most bytes one log page asks for.
pub const FOLLOW_PAGE_BYTES: u64 = 8_000_000;

/// The shell line one mvm exec reads memory samples with.
pub fn samples_read_line_of() -> String {
    return format!("cat {}", shell_quote(RENTED_MEMORY_SAMPLES_FILE));
}

/// The shell line one mvm exec reads unprinted log lines and the page marker.
pub fn tail_line_of(log_path: &str, from_line: u64) -> String {
    return format!(
        "tail --lines=+{from_line} {} | head --lines={FOLLOW_PAGE_LINES} | head --bytes={FOLLOW_PAGE_BYTES} ; printf '%s' {}",
        shell_quote(log_path),
        shell_quote(PAGE_END_MARKER)
    );
}

/// The highest memory one action's samples reported,
/// or no reading.
pub fn peak_memory_of_samples(text: &str) -> MemoryPeak {
    let mut readings: Vec<f64> = Vec::new();
    for line in text.split('\n') {
        let trimmed: &str = trim_javascript_whitespace(line);
        if trimmed.is_empty() {
            continue;
        }
        let Some(number) = parse_javascript_number(trimmed) else {
            continue;
        };
        if safe_integer_of(number).is_none() || number < 0.0 {
            continue;
        }
        readings.push(number);
    }
    if readings.is_empty() {
        return MemoryPeak::NotFound;
    }
    let mut highest: f64 = readings[0];
    for reading in readings {
        if reading > highest {
            highest = reading;
        }
    }
    return MemoryPeak::Found { peak_mib: highest };
}
