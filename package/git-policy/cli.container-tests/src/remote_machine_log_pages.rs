//! Log page lines,
//! memory sample lines and peak memory from samples.

/// Import the shell quoting helper that wraps the log path and marker words of the shell lines.
use git_policy_rented_try::guest_script_script_text::shell_quote;
/// Import the path of the memory samples file the sample read line prints.
use crate::remote_machine_layout::RENTED_MEMORY_SAMPLES_FILE;
/// Import the JavaScript-compatible number parsing:
/// one parser reads a sample line as a number,
/// the safe-integer check rejects a value JavaScript could not hold,
/// and the trimmer strips whitespace the way `trim()` does.
use git_policy_rented_try::rented_options_javascript_text::{
    parse_javascript_number,
    safe_integer_of,
};
/// Import the memory peak record the parsed samples yield.
use crate::rented_options_timeline::MemoryPeak;
/// Import the trim of both ends as JavaScript does it.
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;

/// The marker printed after a log page so mvm's trailing newline strip keeps a page end.
pub const PAGE_END_MARKER: &str = "RENTED-MACHINE-PAGE-END";

/// Most bytes one log page asks for.
/// A page is one call to the machine,
/// and a call to Google Cloud took 10 to 34 seconds on 2026-12-23 whatever it carried.
/// A bound of 4,000 lines stood here as well:
/// the 184,522 lines of a whole gate then took 47 calls,
/// and the finished machine waited 18 minutes for the last of them.
pub const FOLLOW_PAGE_BYTES: u64 = 8_000_000;

/// The shell line one mvm exec reads memory samples with.
pub fn samples_read_line_of() -> String {
    return format!("cat {}", shell_quote(RENTED_MEMORY_SAMPLES_FILE));
}

/// The shell line one mvm exec reads unprinted log lines and the page marker.
pub fn tail_line_of(
    log_path: &str,
    from_line: u64,
) -> String {
    return format!(
        "tail --lines=+{from_line} {} | head --bytes={FOLLOW_PAGE_BYTES} ; printf '%s' {}",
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
    return MemoryPeak::Found {
        peak_mib: highest,
    };
}
