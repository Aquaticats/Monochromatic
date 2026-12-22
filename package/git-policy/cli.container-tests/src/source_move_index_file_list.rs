//! What:
//!  An index's file list,
//!  the dependency order it must hold,
//!  and the entries an index writes beside it.
//! Why:
//!  The index planners need one place that turns a folder's files into the list an index carries and reads the list back.
//!  Captured from `package/git-policy/cli/bin/native-source-folder-move-an-indexs-file-list.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { dependencyOrder, docEntriesOf, entryLine, indexListOf, indexWithEntries, indexWithList } from './native-source-folder-move-an-indexs-file-list.ts';
//! ```

/// Import the index marker lines.
use crate::module_index_parts::MARKER_LINES;
/// Import the UTF-16 length helper.
use crate::module_index_text_units::utf16_len;
/// Import the block sentence reader.
use crate::source_move_index_target_folder_files::sentence_of_block;
/// Import the narrow records and constants.
use crate::source_move_index_types::{
    DOC_MARKER,
    ENTRY_OPENING,
    INDENTED_DOC_SPACES,
    LIST_MARKER_OPENING,
    LIST_MARKER_WORDS,
    PUNCTUATION_AND_SPACES,
    TargetBlock,
};

/// The file names one index's top doc lists,
/// in the order it lists them.
pub fn index_list_of(text: &str) -> Vec<String> {
    // The listed names in the doc's order.
    let mut names: Vec<String> = Vec::new();
    for line in text.split('\n') {
        if !line.starts_with(DOC_MARKER) {
            break;
        }
        let trimmed: &str = line.trim();
        if let Some(rest) = trimmed.strip_prefix(ENTRY_OPENING)
            && let Some(close) = rest.find('`')
            && close > 0
        {
            names.push(rest[..close].to_string());
        }
    }
    return names;
}

/// The position after one sentence's last character that is neither punctuation nor a space.
fn after_the_last_word(characters: &[char]) -> usize {
    // The position after the sentence's last word.
    let mut end: usize = characters.len();
    while end > 0 && PUNCTUATION_AND_SPACES.contains(characters[end - 1]) {
        end -= 1;
    }
    return end;
}

/// One sentence the block cut short,
/// made a sentence of by replacing its trailing punctuation with one period.
fn sentence_of(text: &str) -> String {
    // The sentence's own characters without outer spaces.
    let trimmed: &str = text.trim();
    let characters: Vec<char> = trimmed.chars().collect();
    let end: usize = after_the_last_word(&characters);
    // The sentence text without its trailing punctuation and spaces.
    let kept: String = characters[..end].iter().collect();
    if kept.is_empty() {
        return String::new();
    }
    return format!("{kept}.");
}

/// One list entry's line,
/// with the sentence the target tree's block gives its file.
pub fn entry_line(
    name: &str,
    sentence: &str,
) -> String {
    if sentence.is_empty() {
        return format!("{ENTRY_OPENING}{name}`");
    }
    return format!("{ENTRY_OPENING}{name}`: {}", sentence_of(sentence));
}

/// One index's text with its file list replaced by the given order.
pub fn index_with_list(
    text: &str,
    order: &[String],
    block: Option<&TargetBlock>,
) -> String {
    let entries: Vec<Vec<String>> = order
        .iter()
        .map(|name| {
            let sentence: String = sentence_of_block(block, name);
            return vec![entry_line(name, &sentence)];
        })
        .collect();
    return index_with_entries(text, &entries);
}

/// One file name one line gives as a list entry,
/// or empty when the line is no entry.
fn entry_name_in(line: &str) -> String {
    let trimmed: &str = line.trim();
    let rest: &str = match trimmed.strip_prefix(ENTRY_OPENING) {
        Some(found) => found,
        None => return String::new(),
    };
    match rest.find('`') {
        Some(close) if close > 0 => return rest[..close].to_string(),
        _ => return String::new(),
    }
}

/// Whether one line of a top doc is indented under the entry above it.
fn is_an_indented_doc_line(line: &str) -> bool {
    let rest: &str = match line.strip_prefix(DOC_MARKER) {
        Some(found) => found,
        None => return false,
    };
    let trimmed: &str = rest.trim_start();
    let spaces: usize = utf16_len(rest) - utf16_len(trimmed);
    return spaces >= INDENTED_DOC_SPACES && spaces < utf16_len(rest);
}

/// One index's doc list,
/// with each entry's own lines kept and its name beside them.
pub fn doc_entries_of(text: &str) -> Vec<(String, Vec<String>)> {
    // Each entry's lines in first-seen order.
    let mut entries: Vec<(String, Vec<String>)> = Vec::new();
    // The lines of the entry being read.
    let mut current: Vec<String> = Vec::new();
    // The name of the entry being read.
    let mut name: String = String::new();
    for line in text.split('\n') {
        let head: String = entry_name_in(line);
        if !head.is_empty() {
            if !name.is_empty() {
                set_doc_entry(&mut entries, &name, current);
            }
            current = vec![line.to_string()];
            name = head;
            continue;
        }
        if !line.starts_with(DOC_MARKER) {
            break;
        }
        if name.is_empty() {
            continue;
        }
        if is_an_indented_doc_line(line) {
            current.push(line.to_string());
        }
    }
    if !name.is_empty() {
        set_doc_entry(&mut entries, &name, current);
    }
    return entries;
}

/// Set one doc entry,
/// keeping its first insertion position when the name is already present.
pub(crate) fn set_doc_entry(
    entries: &mut Vec<(String, Vec<String>)>,
    name: &str,
    lines: Vec<String>,
) {
    for entry in entries.iter_mut() {
        if entry.0 == name {
            entry.1 = lines;
            return;
        }
    }
    entries.push((name.to_string(), lines));
}

/// The lines of one doc entry,
/// when the index carries it.
pub(crate) fn doc_entry_lines(
    entries: &[(String, Vec<String>)],
    name: &str,
) -> Option<Vec<String>> {
    for entry in entries {
        if entry.0 == name {
            return Some(entry.1.clone());
        }
    }
    return None;
}

/// The last line of the block that opens one index's list.
fn end_of_the_markers_block(
    lines: &[String],
    marker: usize,
) -> usize {
    // The position being read.
    let mut end: usize = marker;
    while end + 1 < lines.len()
        && !lines[end].contains(LIST_MARKER_WORDS)
        && lines[end + 1].trim().starts_with(DOC_MARKER)
    {
        end += 1;
    }
    return end;
}

/// The first line after one index's own list of files.
fn after_the_lists_entries(
    lines: &[String],
    end: usize,
) -> usize {
    // The position being read.
    let mut after: usize = end + 1;
    while after < lines.len() && (lines[after].trim() == DOC_MARKER || lines[after].trim() == "//")
    {
        after += 1;
    }
    while after < lines.len() && lines[after].trim().starts_with(ENTRY_OPENING) {
        after += 1;
        while after < lines.len() && is_an_indented_doc_line(&lines[after]) {
            after += 1;
        }
    }
    return after;
}

/// One index's text with its file list replaced by the entries the move wrote.
pub fn index_with_entries(
    text: &str,
    entries: &[Vec<String>],
) -> String {
    // The index's own lines.
    let lines: Vec<String> = text.split('\n').map(String::from).collect();
    // The position of the line that opens the list.
    let marker: Option<usize> = lines
        .iter()
        .position(|line| return line.contains(LIST_MARKER_OPENING));
    let marker_at: usize = match marker {
        Some(found) => found,
        None => {
            // The rebuilt lines with a fresh marker block.
            let mut rebuilt: Vec<String> = Vec::new();
            for line in MARKER_LINES {
                rebuilt.push((*line).to_string());
            }
            rebuilt.push(DOC_MARKER.to_string());
            for entry in entries {
                rebuilt.extend(entry.iter().cloned());
            }
            rebuilt.push(String::new());
            rebuilt.extend(lines);
            return rebuilt.join("\n");
        }
    };
    let end: usize = end_of_the_markers_block(&lines, marker_at);
    let after: usize = after_the_lists_entries(&lines, end);
    // The rebuilt lines around the replaced list.
    let mut rebuilt: Vec<String> = Vec::new();
    rebuilt.extend(lines[..=end].iter().cloned());
    rebuilt.push(DOC_MARKER.to_string());
    for entry in entries {
        rebuilt.extend(entry.iter().cloned());
    }
    rebuilt.extend(lines[after..].iter().cloned());
    return rebuilt.join("\n");
}
