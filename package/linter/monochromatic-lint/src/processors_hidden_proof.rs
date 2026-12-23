//! What:
//!  A local proof that a hidden-line layer's projected edit keeps its extraction.
//! Why:
//!  Stripping a leading `#` marker is a per-line operation,
//!  so an edit after the line's decision
//!  bytes keeps the same marker unless a new line it writes gains or loses one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // prove(mapping, normalizedEdits, hostEdits): boolean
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
    hidden_line_keeps_tail,
    line_ending,
    line_holding,
    replacement_lines,
};

/// What:
///  Prove a hidden-line edit without re-extracting the fence body.
/// Why:
///  The local checks keep every new line's hidden marker and leave the original lines' leading
///  bytes alone;
///  an unproved shape returns false for exact re-extraction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function proven(mapping, normalized, host): boolean;
/// ```
pub(crate) fn proven(
    mapping: &Mapping,
    normalized: &[Edit],
    host: &[Edit],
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
        if line.prefix.is_empty() {
            let written: &str = &mapping.text[line.start..line.end];
            let content: &str = written.strip_suffix(ending).unwrap_or(written);
            // A line with no stripped marker can gain one from an edit near its first characters.
            if content.starts_with('#') || content.starts_with([' ', '\t']) {
                return false;
            }
        }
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
                if !hidden_line_keeps_tail(line.prefix.as_str(), "") {
                    return false;
                }
                continue;
            }
            if !hidden_line_keeps_tail(line.prefix.as_str(), content) {
                return false;
            }
        }
        if edit.end > last_content_end {
            return false;
        }
    }
    return true;
}
