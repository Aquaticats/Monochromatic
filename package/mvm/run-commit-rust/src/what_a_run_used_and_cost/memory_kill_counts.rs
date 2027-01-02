//! What:
//!     Reading the guest's count of processes killed for memory
//!     and saying whether it grew while the command ran.
//! Why:
//!     A growing count explains a failed command and tells the next run to ask for more memory.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! memoryKillCountsFromMetrics(text); memoryKillsOf(counts);
//! ```

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` follows Unicode White_Space and differs at U+FEFF and U+0085.
/// Why:
///     The metrics reader trims each field as JavaScript's `String.prototype.trim` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// raw.trim();
/// ```
use monochromatic_javascript_text::{
    parse_javascript_number,
    trim_javascript,
};

/// What:
///     The two memory-kill counts a metrics file carried,
///     when it carried them.
/// Why:
///     A missing field stays missing so the growth check knows the guest offered no count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MemoryKillCounts = { memoryKillCountStart?: number; memoryKillCountEnd?: number };
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct MemoryKillCounts {
    /// Count before the command ran.
    pub memory_kill_count_start: Option<f64>,
    /// Count after the command ran.
    pub memory_kill_count_end: Option<f64>,
}

/// What:
///     Field holding the memory-kill count before the command ran.
/// Why:
///     Both the metrics reader and this count reader name this field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEMORY_KILL_COUNT_START_FIELD = 'memory_kill_count_start';
/// ```
const MEMORY_KILL_COUNT_START_FIELD: &str = "memory_kill_count_start";

/// What:
///     Field holding the memory-kill count after the command ran.
/// Why:
///     The end count is compared with the start count for growth.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEMORY_KILL_COUNT_END_FIELD = 'memory_kill_count_end';
/// ```
const MEMORY_KILL_COUNT_END_FIELD: &str = "memory_kill_count_end";

/// What:
///     Whether a field is a whole nonnegative number in ASCII digits.
/// Why:
///     A truncated or signed field is no count and must not be read as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// raw.length !== 0 && /^[0-9]+$/.test(raw);
/// ```
fn is_whole_count(raw: &str) -> bool {
    if raw.is_empty() {
        return false;
    }
    for character in raw.chars() {
        if !character.is_ascii_digit() {
            return false;
        }
    }
    return true;
}

/// What:
///     Read one whole-number field from the metrics lines,
///     first valid match wins.
/// Why:
///     A later duplicate line does not replace an earlier valid count,
///     matching the TypeScript scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// wholeFieldOf({ lines, name });
/// ```
fn whole_field_of(
    lines: &[&str],
    name: &str,
) -> Option<f64> {
    for line in lines {
        // Position of the field's equals sign.
        let Some(equals) = line.find('=') else {
            continue;
        };
        if equals == 0 {
            continue;
        }
        // Field name before the equals sign.
        let key = trim_javascript(&line[..equals]);
        if key != name {
            continue;
        }
        // Field text after the equals sign.
        let raw = trim_javascript(&line[equals + 1..]);
        if is_whole_count(raw) {
            return Some(parse_javascript_number(raw));
        }
    }
    return None;
}

/// What:
///     Read the two memory-kill counts from metrics text.
/// Why:
///     The metrics file states them as whole counts,
///     and each is ignored when absent or not whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// memoryKillCountsFromMetrics(text);
/// ```
pub(crate) fn memory_kill_counts_from_metrics(text: &str) -> MemoryKillCounts {
    // Lines of the metrics file.
    let lines: Vec<&str> = text.split('\n').collect();
    return MemoryKillCounts {
        memory_kill_count_start: whole_field_of(lines.as_slice(), MEMORY_KILL_COUNT_START_FIELD),
        memory_kill_count_end: whole_field_of(lines.as_slice(), MEMORY_KILL_COUNT_END_FIELD),
    };
}

/// What:
///     How many memory kills the command added,
///     zero when the count did not grow.
/// Why:
///     Only growth during the command counts as this command's memory kills.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// memoryKillsOf(counts);
/// ```
pub(crate) fn memory_kills_of(
    memory_kill_count_start: Option<f64>,
    memory_kill_count_end: Option<f64>,
) -> f64 {
    let (Some(start), Some(end)) = (memory_kill_count_start, memory_kill_count_end) else {
        return 0.0;
    };
    if end <= start {
        return 0.0;
    }
    return end - start;
}
