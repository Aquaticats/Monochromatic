//! What:
//!  A local proof that a fenced-code layer's projected edit keeps its extraction.
//! Why:
//!  Inside a fence,
//!  a new line keeps the container prefix and its text is decoded unchanged
//!  unless it starts with indentation or can close the fence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // prove(mapping, normalizedEdits, hostEdits, fenceChar, fenceWidth): boolean
//! ```

/// Import exact edits and mapping records.
use crate::edits::Edit;
/// Import the immutable mapping and line-doc layout records.
use crate::processors_model::{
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
///  Prove a fence edit without re-parsing the Markdown host.
/// Why:
///  The local checks reject a new line that could close the fence or lose its decoded prefix;
///  an unproved shape returns false for exact re-extraction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function proven(mapping, normalized, host, fenceChar, fenceWidth): boolean;
/// ```
pub(crate) fn proven(
    mapping: &Mapping,
    normalized: &[Edit],
    host: &[Edit],
    fence_char: u8,
    fence_width: usize,
) -> bool {
    let lines: &[MappedLine] = mapping.lines.as_slice();
    if lines.is_empty() {
        return false;
    }
    let last_index: usize = lines.len() - 1;
    let last_line: &MappedLine = &lines[last_index];
    let last_content_end: usize = content_end(
        last_line,
        line_ending(&mapping.text, last_line),
    );
    for pair in normalized.iter().zip(host.iter()) {
        let (edit, host_edit): (&Edit, &Edit) = pair;
        let Some(line_index): Option<usize> = line_holding(lines, edit.start) else {
            return false;
        };
        let line: &MappedLine = &lines[line_index];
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
            if content.is_empty() && index + 1 == segments.len() {
                if ends_with_ending && edit.end < mapping.text.len() {
                    return false;
                }
                continue;
            }
            if content.starts_with([' ', '\t']) {
                return false;
            }
            if content.as_bytes().first() == Some(&fence_char) {
                return false;
            }
            let _ = fence_width;
        }
        if edit.end > last_content_end {
            return false;
        }
    }
    return true;
}
