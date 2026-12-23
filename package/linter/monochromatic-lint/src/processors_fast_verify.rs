//! What:
//!  Prove a projected processor fix keeps its container without re-extracting the host.
//! Why:
//!  Re-extracting the whole host for each finding parsed a 219 KB Rust file once per finding.
//!  A local proof answers the same question from the edited lines,
//!  and any edit it cannot prove falls back to
//!  the full re-extraction,
//!  so refusals and accepted bytes stay the same.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // prove(mapping, parent, normalizedEdits, hostEdits): boolean
//! // true means re-extraction is known to equal the normalized rewrite.
//! ```

/// Import exact edits and immutable mapping facts.
use crate::edits::Edit;
/// Import the container guard and mapped-line records the proofs read.
use crate::processors_model::{
    Guard,
    Mapping,
    MappedLine,
};
/// Count the mapping lines a test build steps over.
#[cfg(test)]
use crate::counted_work;

/// What:
///  The text a host edit's normalized replacement splits into between line endings.
/// Why:
///  `edit_to_parent` encodes every virtual line ending as the authored parent ending and repeats the
///  line prefix after it,
///  so checking that relation proves the host replacement matches the virtual rewrite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replacementLines(prefix: string, normalized: string, host: string, ending: string):
///   { segments: string[]; endsWithEnding: boolean } | undefined;
/// ```
pub(super) fn replacement_lines<'text>(
    prefix: &str,
    normalized: &'text str,
    host: &'text str,
    ending: &str,
) -> Option<(Vec<&'text str>, bool)> {
    let normalized_segments: Vec<&'text str> = normalized.split(ending).collect();
    let host_segments: Vec<&'text str> = host.split(ending).collect();
    if normalized_segments.len() != host_segments.len() {
        return None;
    }
    if normalized_segments.first().copied().unwrap_or("") != host_segments.first().copied().unwrap_or("")
    {
        return None;
    }
    for index in 1..normalized_segments.len() {
        // The host segment repeats the prefix before the virtual segment's own bytes.
        let content: &'text str = host_segments.get(index)?.strip_prefix(prefix)?;
        if content != normalized_segments.get(index).copied().unwrap_or("") {
            return None;
        }
    }
    return Some((normalized_segments, normalized.ends_with(ending)));
}

/// What:
///  The zero-based mapped line whose virtual range holds a byte offset.
/// Why:
///  One binary search over ordered lines replaces walking every line of a long doc run for each finding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lineHolding(lines: MappedLine[], offset: number): number | undefined;
/// ```
pub(super) fn line_holding(
    lines: &[MappedLine],
    offset: usize,
) -> Option<usize> {
    let mut low: usize = 0;
    let mut high: usize = lines.len();
    while low < high {
        let middle: usize = low + (high - low) / 2;
        #[cfg(test)]
        counted_work::note_mapping_line_step();
        let line: &MappedLine = lines.get(middle)?;
        if line.end > offset {
            high = middle;
        } else {
            low = middle + 1;
        }
    }
    let line: &MappedLine = lines.get(low)?;
    // A byte at a line's start belongs to that line; a byte at its end belongs to the next one.
    if line.start <= offset && offset < line.end {
        return Some(low);
    }
    return None;
}

/// What:
///  The authored line ending at the end of a mapped virtual line.
/// Why:
///  A new line repeats the parent ending the projection encoded,
///  which the copied line preserves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lineEnding(text: string, line: MappedLine): string | undefined;
/// ```
pub(super) fn line_ending(
    text: &str,
    line: &MappedLine,
) -> Option<&'static str> {
    let written: &str = &text[line.start..line.end];
    if written.ends_with("\r\n") {
        return Some("\r\n");
    }
    if written.ends_with('\n') {
        return Some("\n");
    }
    if written.ends_with('\r') {
        return Some("\r");
    }
    return None;
}

/// What:
///  The last byte of a line before its line ending.
/// Why:
///  An edit that crosses this byte would consume the ending that separates the container from what follows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function contentEnd(line: MappedLine, ending: string | undefined): number;
/// ```
pub(super) fn content_end(
    line: &MappedLine,
    ending: Option<&str>,
) -> usize {
    return line.end - ending.map_or(0, str::len);
}

/// What:
///  The byte at `index` of the concatenated `prefix + tail`,
///  or `None` past its end.
/// Why:
///  The hidden-line proof reads indentation and marker bytes across the two strings without allocating their join.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hiddenByteAt(prefix: string, tail: string, index: number): number | undefined;
/// ```
fn hidden_byte_at(
    prefix: &str,
    tail: &str,
    index: usize,
) -> Option<u8> {
    if index < prefix.len() {
        return prefix.as_bytes().get(index).copied();
    }
    return tail.as_bytes().get(index - prefix.len()).copied();
}

/// What:
///  Whether `hidden(prefix + tail)` leaves exactly `tail`.
/// Why:
///  A new line inserted into a hidden-line layer keeps the original marker only when re-stripping removes
///  the same prefix bytes and nothing of the text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hiddenLineKeepsTail(prefix: string, tail: string): boolean;
/// ```
pub(super) fn hidden_line_keeps_tail(
    prefix: &str,
    tail: &str,
) -> bool {
    let total: usize = prefix.len() + tail.len();
    let mut indent: usize = 0;
    while indent < total {
        let Some(byte) = hidden_byte_at(prefix, tail, indent) else {
            break;
        };
        if byte != b' ' && byte != b'\t' {
            break;
        }
        indent += 1;
    }
    let rest: usize = total - indent;
    let first: Option<u8> = hidden_byte_at(prefix, tail, indent);
    let second: Option<u8> = hidden_byte_at(prefix, tail, indent + 1);
    let starts_hash_space: bool = first == Some(b'#') && second == Some(b' ');
    let starts_hash_hash: bool = first == Some(b'#') && second == Some(b'#');
    let only_hash: bool = rest == 1 && first == Some(b'#');
    let mut payload: usize = 0;
    if starts_hash_space || starts_hash_hash {
        payload += indent + 1;
    }
    if only_hash {
        payload += indent + 1;
    }
    if starts_hash_space {
        payload += 1;
    }
    return payload == prefix.len();
}

/// What:
///  Whether a local proof established the projected rewrite for one mapping layer.
/// Why:
///  The caller falls back to full re-extraction whenever this answers false,
///  so an unproved shape keeps the exact old verification.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function proven(mapping, parent, normalized: Edit[], host: Edit[]): boolean;
/// ```
pub(crate) fn proven(
    mapping: &Mapping,
    parent: &Mapping,
    normalized: &[Edit],
    host: &[Edit],
) -> bool {
    if normalized.len() != host.len() {
        return false;
    }
    match mapping.guard {
        Guard::Docs {
            line_layout: Some(ref layout),
            ..
        } => {
            return crate::processors_line_doc_proof::proven(
                mapping,
                normalized,
                host,
                layout,
            );
        }
        Guard::Docs {
            line_layout: None,
            ..
        } => {
            return false;
        }
        Guard::Fence {
            fence_char,
            fence_width,
            ..
        } => {
            return crate::processors_fence_proof::proven(
                mapping,
                normalized,
                host,
                fence_char,
                fence_width,
            );
        }
        Guard::Prepared => {
            if !matches!(parent.guard, Guard::Fence { .. }) {
                return false;
            }
            return crate::processors_hidden_proof::proven(mapping, normalized, host);
        }
        Guard::Root | Guard::Step => {
            return false;
        }
    }
}
