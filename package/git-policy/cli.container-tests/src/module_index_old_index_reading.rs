//! What:
//!  One old index read into the top doc's paragraph,
//!  its list entries,
//!  its fence,
//!  and the body's carried items and findings.
//! Why:
//!  The splitter and the retired-index helper both need the same parsing of the top doc,
//!  list and fence,
//!  including the no-marker fallback that refuses non-folder list entries under no marker.
//!  Captured from `package/git-policy/cli/bin/native-one-index-per-target-folder-reading-an-old-index.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { parseOldIndex, theTopDocWithoutTheList } from './native-one-index-per-target-folder-reading-an-old-index.ts';
//! ```

/// Import the body reader and its answer.
use crate::module_index_body_reading::read_body;
/// Import the line predicates and readers used by the top-doc parser.
use crate::module_index_line_text::{
    backticked_name,
    is_blank_doc_line,
    is_continuation_line,
    is_entry_line,
    is_fence_opening,
    paragraph_words,
};
/// Import the marker constant that names the file list paragraph.
use crate::module_index_parts::MARKER_WORDS;
/// Import the paragraph and parsed-index records.
use crate::module_index_parts::{
    LineFinding,
    NO_PARAGRAPH,
    OldEntry,
    Paragraph,
    ParsedOldIndex,
    UnsplitReason,
};
/// Import the body answer type.
use crate::module_index_reading_parts::ReadBodyAnswer;
/// Import UTF-16 slice helpers that match JavaScript string positions.
use crate::module_index_text_units::slice_from_unit;

/// The two characters every top-doc line opens with.
const DOC_PREFIX: &str = "//!";
/// The text a list entry writes before its file name.
const ENTRY_PREFIX_LENGTH: usize = 6;

/// The lines of one text,
/// with the empty last line a final newline leaves out.
pub fn lines_of(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = text.split('\n').map(String::from).collect();
    let last_is_empty: bool = match lines.last() {
        Some(last) => last.is_empty(),
        None => false,
    };
    if last_is_empty {
        lines.pop();
    }
    return lines;
}

/// Every paragraph of one run of top-doc lines,
/// split at every blank `//!` line.
pub fn paragraphs_of(
    lines: &[String],
    from: usize,
    to: usize,
) -> Vec<Paragraph> {
    let mut paragraphs: Vec<Paragraph> = Vec::new();
    if from > to {
        return paragraphs;
    }
    let mut open: Option<usize> = None;
    let mut position: usize = from;
    while position <= to {
        let line: String = match lines.get(position) {
            Some(found) => found.clone(),
            None => String::new(),
        };
        let ends: bool = position == to || is_blank_doc_line(&line);
        if !ends {
            if open.is_none() {
                open = Some(position);
            }
            position += 1;
            continue;
        }
        if let Some(start) = open {
            paragraphs.push(Paragraph {
                start: isize::try_from(start).expect("line number fits in isize"),
                end: isize::try_from(position).expect("line number fits in isize"),
            });
            open = None;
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
    let mut entries: Vec<OldEntry> = Vec::new();
    let mut position: usize = from;
    while position < to {
        let line: String = match lines.get(position) {
            Some(found) => found.clone(),
            None => String::new(),
        };
        if is_blank_doc_line(&line) {
            position += 1;
            continue;
        }
        if !is_entry_line(&line) {
            break;
        }
        let mut body: Vec<String> = vec![line.clone()];
        let mut after: usize = position + 1;
        while after < to {
            let continuation: String = match lines.get(after) {
                Some(found) => found.clone(),
                None => String::new(),
            };
            if !is_continuation_line(&continuation) {
                break;
            }
            body.push(continuation);
            after += 1;
        }
        let number: usize = position + 1;
        let text_without_prefix: String = slice_from_unit(&line, ENTRY_PREFIX_LENGTH);
        let trimmed: String = text_without_prefix.trim().to_string();
        let file: String = backticked_name(&trimmed);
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

/// Every list entry the top doc writes with no marker above it,
/// which this reading cannot place.
fn entries_under_no_marker(
    lines: &[String],
    to: usize,
) -> Vec<LineFinding> {
    let mut findings: Vec<LineFinding> = Vec::new();
    let mut position: usize = 0;
    while position < to {
        let line: String = match lines.get(position) {
            Some(found) => found.clone(),
            None => String::new(),
        };
        if !is_entry_line(&line) {
            position += 1;
            continue;
        }
        let text_without_prefix: String = slice_from_unit(&line, ENTRY_PREFIX_LENGTH);
        let name: String = backticked_name(&text_without_prefix);
        if !name.ends_with('/') {
            findings.push(LineFinding {
                line: position + 1,
                text: line,
                block: Vec::new(),
                reason: UnsplitReason::CannotBeRead,
            });
        }
        position += 1;
    }
    return findings;
}

/// The lines of one run with every blank `//!` line cut from both ends.
fn trimmed_ends(lines: &[String]) -> Vec<String> {
    let mut from: usize = 0;
    while from < lines.len() && is_blank_doc_line(&lines[from]) {
        from += 1;
    }
    let mut to: usize = lines.len();
    while to > from && is_blank_doc_line(&lines[to - 1]) {
        to -= 1;
    }
    return lines[from..to].to_vec();
}

/// Reads one old index's whole text into the parts a new index is built from.
pub fn parse_old_index(text: &str) -> ParsedOldIndex {
    let lines: Vec<String> = lines_of(text);
    let first_body_line: Option<usize> = lines
        .iter()
        .position(|line| return !line.starts_with(DOC_PREFIX));
    let body_start: usize = match first_body_line {
        Some(found) => found,
        None => lines.len(),
    };
    let body: ReadBodyAnswer = read_body(&lines, body_start);
    let paragraphs: Vec<Paragraph> = paragraphs_of(&lines, 0, body_start);
    let fence_paragraph: Paragraph = {
        let mut found: Paragraph = NO_PARAGRAPH;
        for candidate in &paragraphs {
            let start_index: usize =
                usize::try_from(candidate.start).expect("paragraph start is non-negative");
            let line: String = match lines.get(start_index) {
                Some(value) => value.clone(),
                None => String::new(),
            };
            if is_fence_opening(&line) {
                found = *candidate;
                break;
            }
        }
        found
    };
    let fence: Vec<String> = if fence_paragraph.start == NO_PARAGRAPH.start {
        Vec::new()
    } else {
        let fence_start: usize =
            usize::try_from(fence_paragraph.start).expect("fence start is non-negative");
        let fence_end: usize =
            usize::try_from(fence_paragraph.end).expect("fence end is non-negative");
        lines[fence_start..fence_end].to_vec()
    };
    let marker: Paragraph = {
        let mut found: Paragraph = NO_PARAGRAPH;
        for candidate in &paragraphs {
            let start_index: usize =
                usize::try_from(candidate.start).expect("paragraph start is non-negative");
            let end_index: usize =
                usize::try_from(candidate.end).expect("paragraph end is non-negative");
            if paragraph_words(&lines[start_index..end_index]) == MARKER_WORDS {
                found = *candidate;
                break;
            }
        }
        found
    };
    if marker.start == NO_PARAGRAPH.start {
        let top_doc_end: usize = if fence_paragraph.start == NO_PARAGRAPH.start {
            body_start
        } else {
            usize::try_from(fence_paragraph.start).expect("fence start is non-negative")
        };
        let paragraph: Vec<String> = trimmed_ends(&lines[..top_doc_end]);
        let mut findings: Vec<LineFinding> = body.findings.clone();
        findings.extend(entries_under_no_marker(&lines, body_start));
        return ParsedOldIndex {
            paragraph,
            note_after_the_list: Vec::new(),
            fence,
            entries: Vec::new(),
            items: body.items,
            findings,
        };
    }
    let marker_start: usize = usize::try_from(marker.start).expect("marker start is non-negative");
    let marker_end: usize = usize::try_from(marker.end).expect("marker end is non-negative");
    let list_limit: usize = if fence_paragraph.start == NO_PARAGRAPH.start {
        body_start
    } else {
        usize::try_from(fence_paragraph.start).expect("fence start is non-negative")
    };
    let (entries, list_end): (Vec<OldEntry>, usize) = read_entries(&lines, marker_end, list_limit);
    let mut note_lines: Vec<String> = Vec::new();
    if list_end < list_limit {
        note_lines.extend(lines[list_end..list_limit].iter().cloned());
    }
    if fence_paragraph.start != NO_PARAGRAPH.start {
        let fence_end: usize =
            usize::try_from(fence_paragraph.end).expect("fence end is non-negative");
        if fence_end < body_start {
            note_lines.extend(lines[fence_end..body_start].iter().cloned());
        }
    }
    let paragraph: Vec<String> = trimmed_ends(&lines[..marker_start]);
    let note_after_the_list: Vec<String> = trimmed_ends(&note_lines);
    return ParsedOldIndex {
        paragraph,
        note_after_the_list,
        fence,
        entries,
        items: body.items,
        findings: body.findings,
    };
}

/// One old index's top doc without the list of files the folder it names held,
/// every other line whole and unchanged.
pub fn the_top_doc_without_the_list(text: &str) -> String {
    let parsed: ParsedOldIndex = parse_old_index(text);
    let parts: [Vec<String>; 3] = [parsed.paragraph, parsed.note_after_the_list, parsed.fence];
    let mut kept: Vec<String> = Vec::new();
    for part in parts {
        let joined: String = part.join("\n");
        if !joined.trim().is_empty() {
            kept.push(joined);
        }
    }
    return kept.join("\n\n");
}
