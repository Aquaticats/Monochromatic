//! What:
//!  Reading one old index's text into top-doc parts,
//!  list entries,
//!  body items and findings.
//! Why:
//!  The splitter needs the old paragraph,
//!  note,
//!  fence,
//!  entries and body items,
//!  and a retired index keeps its top doc without its file list.
//!  Captured from `native-one-index-per-target-folder-reading-an-old-index.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { parseOldIndex, theTopDocWithoutTheList } from './native-one-index-per-target-folder-reading-an-old-index.ts';
//! ```

/// Import the line and body readers.
use crate::source_placement_old_index_body::read_body;
/// Import the old-index part records and marker words.
use crate::source_placement_old_index_parts::{
    LineFinding,
    MARKER_WORDS,
    NO_PARAGRAPH,
    OldEntry,
    Paragraph,
    ParsedOldIndex,
    UnsplitReason,
};
/// Import doc-line helpers.
use crate::source_placement_old_index_lines::{
    backticked_name,
    is_blank_doc_line,
    is_continuation_line,
    is_entry_line,
    is_fence_opening,
    paragraph_words,
};
/// Import trailing-empty-aware line splitting.
use crate::source_placement_text_lines::lines_without_trailing_empty;

/// The text a list entry writes before its file name.
const ENTRY_PREFIX: &str = "//! - ";

/// Every paragraph of one run of top-doc lines,
/// split at blank doc lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function paragraphsOf({ lines, from, to }: { lines: string[]; from: number; to: number }): Paragraph[]
/// ```
pub fn paragraphs_of(
    lines: &[String],
    from: usize,
    to: usize,
) -> Vec<Paragraph> {
    // The paragraphs found so far.
    let mut paragraphs: Vec<Paragraph> = Vec::new();
    // The first line of the paragraph being read, when one is open.
    let mut open_start: Option<usize> = None;
    // The position walked, which reaches `to` to close the last paragraph.
    let mut position: usize = from;
    while position <= to {
        // The line this position holds, empty at the run's end.
        let line: &str = lines.get(position).map(String::as_str).unwrap_or("");
        let ends: bool = position == to || is_blank_doc_line(line);
        if !ends {
            if open_start.is_none() {
                open_start = Some(position);
            }
            position += 1;
            continue;
        }
        if let Some(start) = open_start {
            paragraphs.push(Paragraph {
                start,
                end: position,
            });
            open_start = None;
        }
        position += 1;
    }
    return paragraphs;
}

/// Every list entry between two lines,
/// with the line after the list.
fn read_entries(
    lines: &[String],
    from: usize,
    to: usize,
) -> (Vec<OldEntry>, usize) {
    // The entries read so far.
    let mut entries: Vec<OldEntry> = Vec::new();
    // The position of the next line to read.
    let mut position: usize = from;
    while position < to {
        let line: &str = lines.get(position).map(String::as_str).unwrap_or("");
        if is_blank_doc_line(line) {
            position += 1;
            continue;
        }
        if !is_entry_line(line) {
            break;
        }
        // The entry's own lines, its first included.
        let mut body: Vec<String> = vec![line.to_string()];
        // The position after the entry's last continuation line.
        let mut after: usize = position + 1;
        while after < to
            && is_continuation_line(lines.get(after).map(String::as_str).unwrap_or(""))
        {
            body.push(lines.get(after).cloned().unwrap_or_default());
            after += 1;
        }
        // The entry's line number, counting the file's first line as 1.
        let number: usize = position + 1;
        // The file name the entry writes, when it writes one.
        let file: String = backticked_name(
            line.strip_prefix(ENTRY_PREFIX).unwrap_or(line).trim(),
        );
        if file.is_empty() {
            entries.push(OldEntry {
                line: number,
                lines: body,
                file: None,
            });
        } else {
            entries.push(OldEntry {
                line: number,
                lines: body,
                file: Some(file),
            });
        }
        position = after;
    }
    return (entries, position);
}

/// Every list entry the top doc writes with no marker above it.
fn entries_under_no_marker(
    lines: &[String],
    to: usize,
) -> Vec<LineFinding> {
    // The findings read so far.
    let mut findings: Vec<LineFinding> = Vec::new();
    let mut position: usize = 0;
    while position < to {
        let line: &str = lines.get(position).map(String::as_str).unwrap_or("");
        if !is_entry_line(line) {
            position += 1;
            continue;
        }
        // The file name the entry writes, ignoring a folder entry ending with a slash.
        let name: String = backticked_name(line.strip_prefix(ENTRY_PREFIX).unwrap_or(line));
        if !name.ends_with('/') {
            findings.push(LineFinding {
                line: position + 1,
                text: line.to_string(),
                block: Vec::new(),
                reason: UnsplitReason::CannotBeRead,
            });
        }
        position += 1;
    }
    return findings;
}

/// The lines of one run with blank `//!` lines cut from both ends.
fn trimmed_ends(lines: &[String]) -> Vec<String> {
    // The position of the first line kept.
    let mut from: usize = 0;
    while from < lines.len() && is_blank_doc_line(&lines[from]) {
        from += 1;
    }
    // The line after the last line kept.
    let mut to: usize = lines.len();
    while to > from && is_blank_doc_line(&lines[to - 1]) {
        to -= 1;
    }
    return lines[from..to].to_vec();
}

/// Read one old index's whole text into the parts a new index is built from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseOldIndex({ text }: { text: string }): ParsedOldIndex
/// ```
pub fn parse_old_index(text: &str) -> ParsedOldIndex {
    // The old index's lines without a trailing empty line.
    let lines: Vec<String> = lines_without_trailing_empty(text);
    // The first body line, or the line after the file when every line is top doc.
    let mut first_body: Option<usize> = None;
    for (index, line) in lines.iter().enumerate() {
        if !line.starts_with("//!") {
            first_body = Some(index);
            break;
        }
    }
    // The first line of the body.
    let body_start: usize = first_body.unwrap_or(lines.len());
    // The body's carried items and findings.
    let body = read_body(&lines, body_start);
    // Every paragraph of the top doc.
    let paragraphs = paragraphs_of(&lines, 0, body_start);
    // The fence paragraph, when the top doc ends with one.
    let mut fence_paragraph: Paragraph = NO_PARAGRAPH;
    for candidate in &paragraphs {
        let line: &str = lines.get(candidate.start).map(String::as_str).unwrap_or("");
        if is_fence_opening(line) {
            fence_paragraph = *candidate;
            break;
        }
    }
    // The fence's own lines.
    let fence: Vec<String> = if fence_paragraph.start == NO_PARAGRAPH.start {
        Vec::new()
    } else {
        lines[fence_paragraph.start..fence_paragraph.end].to_vec()
    };
    // The marker paragraph, when the top doc writes one.
    let mut marker: Paragraph = NO_PARAGRAPH;
    for candidate in &paragraphs {
        let slice: &[String] = &lines[candidate.start..candidate.end];
        if paragraph_words(slice) == MARKER_WORDS {
            marker = *candidate;
            break;
        }
    }
    if marker.start == NO_PARAGRAPH.start {
        let end: usize = if fence_paragraph.start == NO_PARAGRAPH.start {
            body_start
        } else {
            fence_paragraph.start
        };
        let mut findings: Vec<LineFinding> = body.findings;
        findings.extend(entries_under_no_marker(&lines, body_start));
        return ParsedOldIndex {
            paragraph: trimmed_ends(&lines[0..end]),
            note_after_the_list: Vec::new(),
            fence,
            entries: Vec::new(),
            items: body.items,
            findings,
        };
    }
    // The line after the list and the end of the list run.
    let list_end_limit: usize = if fence_paragraph.start == NO_PARAGRAPH.start {
        body_start
    } else {
        fence_paragraph.start
    };
    let (entries, list_end) = read_entries(&lines, marker.end, list_end_limit);
    // The top-doc lines between the list and the fence, and after the fence.
    let mut note_lines: Vec<String> =
        lines[list_end..list_end_limit].to_vec();
    let after_fence: usize = if fence_paragraph.start == NO_PARAGRAPH.start {
        body_start
    } else {
        fence_paragraph.end
    };
    note_lines.extend(lines[after_fence..body_start].to_vec());
    return ParsedOldIndex {
        paragraph: trimmed_ends(&lines[0..marker.start]),
        note_after_the_list: trimmed_ends(&note_lines),
        fence,
        entries,
        items: body.items,
        findings: body.findings,
    };
}

/// One old index's top doc without its file list,
/// keeping paragraph,
/// note and fence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theTopDocWithoutTheList({ text }: { text: string }): string
/// ```
pub fn the_top_doc_without_the_list(text: &str) -> String {
    // The index read into its top-doc parts, ignoring the list entries.
    let parsed = parse_old_index(text);
    // The non-empty parts joined with one blank line.
    let mut parts: Vec<String> = Vec::new();
    for lines in [
        &parsed.paragraph,
        &parsed.note_after_the_list,
        &parsed.fence,
    ] {
        let part: String = lines.join("\n");
        if !part.trim().is_empty() {
            parts.push(part);
        }
    }
    return parts.join("\n\n");
}
