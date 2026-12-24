//! Whether the suite's container and Clippy's fit this machine's memory at once.

/// Import the reader of a podman memory size.
///
/// What:
///     `memory_bytes` turns a size such as `8g` into bytes and answers `Err` for other text.
/// Why:
///     The two bounds compared here are the words the containers are started with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { memoryBytes } from './container-limits.ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::memory_bytes;

/// The line of `/proc/meminfo` naming the memory the machine holds.
const MEMORY_TOTAL_MARK: &str = "MemTotal:";

/// The machine's memory in bytes,
/// from the text of `/proc/meminfo`,
/// whose sizes are in kibibytes.
pub fn memory_total_bytes_of(meminfo: &str) -> Option<u64> {
    for line in meminfo.lines() {
        // What: `strip_prefix` answers the rest of the line when it starts with the mark.
        // Why:  only that one line says what the machine holds.
        let Some(rest) = line.strip_prefix(MEMORY_TOTAL_MARK) else {
            continue;
        };
        // What: `?` answers `None` from the whole function when the line holds no number.
        // Why:  an unreadable total is no total.
        let kibibytes: u64 = rest.split_whitespace().next()?.parse().ok()?;
        return kibibytes.checked_mul(1024);
    }
    return None;
}

/// `Ok` when both bounds fit the machine at once,
/// and otherwise the sentence saying why they do not or cannot be compared.
pub fn both_containers_fit(
    suite_memory: &str,
    clippy_memory: &str,
    machine_bytes: Option<u64>,
) -> Result<(), String> {
    let Some(total) = machine_bytes else {
        return Err(String::from(
            "this machine's memory total could not be read from /proc/meminfo, so Clippy runs after the suite and not beside it",
        ));
    };
    let (Ok(suite), Ok(clippy)) = (memory_bytes(suite_memory), memory_bytes(clippy_memory)) else {
        return Err(format!(
            "the memory bounds {suite_memory} and {clippy_memory} could not be read as sizes, so Clippy runs after the suite and not beside it"
        ));
    };
    if suite.saturating_add(clippy) <= total {
        return Ok(());
    }
    return Err(format!(
        "this machine holds {total} bytes of memory, less than the suite's bound {suite_memory} and Clippy's bound {clippy_memory} together, so Clippy runs after the suite and not beside it"
    ));
}
