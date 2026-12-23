//! What:
//!  A local proof that a line-doc run's projected edit keeps its extraction.
//! Why:
//!  A zero-indent line that survives keeps the run's margin at zero,
//!  and every new line the edit
//!  writes must still begin with the run's doc marker without gaining a conventional space.
//!  Unexplained edits return false so the caller re-extracts the host exactly as before.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // prove(mapping, normalizedEdits, hostEdits, layout): boolean
//! ```

/// Import exact edits and mapping records.
use crate::edits::Edit;
/// Import the line-doc layout facts.
use crate::processors_model::{
    LineDocLayout,
    Mapping,
    MappedLine,
};
/// Import the shared replacement and lookup helpers.
use crate::processors_fast_verify::{
    content_end,
    line_ending,
    line_holding,
    replacement_lines,
};

/// What:
///  Whether a new line with this prefix still extracts its content unchanged.
/// Why:
///  A line doc consumes one conventional space after the marker when present,
///  and four slashes or a marker without its space would stop being a doc comment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function newLineKeepsContent(prefix: string, content: string): boolean;
/// ```
fn new_line_keeps_content(
    prefix: &str,
    content: &str,
) -> bool {
    let trimmed: &str = prefix.trim_start_matches([' ', '\t']);
    let marker: &str = if let Some(rest) = trimmed.strip_prefix("///") {
        if rest.starts_with('/') {
            return false;
        }
        "///"
    } else if trimmed.starts_with("//!") {
        "//!"
    } else {
        return false;
    };
    let after_marker: &str = trimmed.get(marker.len()..).unwrap_or("");
    if !after_marker.is_empty() && after_marker != " " {
        return false;
    }
    let first: Option<u8> = content.as_bytes().first().copied();
    if after_marker.is_empty() {
        // Without a conventional space the marker would consume the next space itself.
        if first == Some(b' ') {
            return false;
        }
        // Four slashes are an ordinary comment, not a doc comment.
        if marker == "///" && first == Some(b'/') {
            return false;
        }
    }
    return true;
}

/// What:
///  Prove one line-doc run's edit without parsing or scanning its host.
/// Why:
///  The common case is a run with a zero margin whose surviving zero-indent line keeps the margin
///  at zero;
///  anything else falls back to full re-extraction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function proven(mapping, normalized, host, layout): boolean;
/// ```
pub(crate) fn proven(
    mapping: &Mapping,
    normalized: &[Edit],
    host: &[Edit],
    layout: &LineDocLayout,
) -> bool {
    if layout.margin != 0 {
        return false;
    }
    let lines: &[MappedLine] = mapping.lines.as_slice();
    if lines.is_empty() {
        return false;
    }
    let zero_total: usize = layout.zero_prefix.last().copied().unwrap_or(0);
    if zero_total == 0 {
        return false;
    }
    let last_index: usize = lines.len() - 1;
    let last_line: &MappedLine = &lines[last_index];
    let last_ending: Option<&str> = line_ending(&mapping.text, last_line);
    let last_content_end: usize = content_end(last_line, last_ending);
    let mut zero_safe: bool = false;
    let mut touched_zero: usize = 0;
    for pair in normalized.iter().zip(host.iter()) {
        let (edit, host_edit): (&Edit, &Edit) = pair;
        let Some(line_index): Option<usize> = line_holding(lines, edit.start) else {
            return false;
        };
        let line: &MappedLine = &lines[line_index];
        // Changing the first byte of a line can change the marker, its optional space or its indent.
        if edit.start <= line.start {
            return false;
        }
        let Some(ending): Option<&str> = line_ending(&mapping.text, line) else {
            return false;
        };
        let Some((segments, ends_with_ending)): Option<(Vec<&str>, bool)> = replacement_lines(
            line.prefix.as_str(),
            edit.replacement.as_str(),
            host_edit.replacement.as_str(),
            ending,
        ) else {
            return false;
        };
        for index in 1..segments.len() {
            let content: &str = segments.get(index).copied().unwrap_or("");
            let tail: &str = if content.is_empty() && index + 1 == segments.len() {
                mapping.text.get(edit.end..).unwrap_or("")
            } else {
                ""
            };
            // A replacement that ended with a line ending continues with the original tail on the new line.
            if content.is_empty() {
                if !ends_with_ending && index + 1 == segments.len() {
                    return false;
                }
                if !new_line_keeps_content(line.prefix.as_str(), tail) {
                    return false;
                }
            } else if !new_line_keeps_content(line.prefix.as_str(), content) {
                return false;
            }
        }
        if edit.end > last_content_end {
            return false;
        }
        let zero_line: bool = layout.zero_prefix[line_index + 1] > layout.zero_prefix[line_index];
        if zero_line {
            zero_safe = true;
        }
        let last_touched: usize = if edit.end == edit.start {
            line_index
        } else {
            match line_holding(lines, edit.end) {
                Some(index) => index.max(line_index),
                None => {
                    if edit.end == mapping.text.len() {
                        last_index.max(line_index)
                    } else {
                        return false;
                    }
                }
            }
        };
        let end_exclusive: usize = (last_touched + 1).min(lines.len());
        let mut zeros: usize = layout.zero_prefix[end_exclusive]
            .saturating_sub(layout.zero_prefix[line_index]);
        if zero_line && edit.start > line.start {
            // The surviving first line keeps the line's first non-space bytes.
            zeros = zeros.saturating_sub(1);
        }
        touched_zero += zeros;
    }
    if !zero_safe && touched_zero >= zero_total {
        return false;
    }
    return true;
}
