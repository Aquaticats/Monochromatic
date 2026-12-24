//! What:
//!  Reading one target folder's block of the target tree's file-by-file page.
//! Why:
//!  The mover reads each block's job sentence,
//!  its `uses/` row and its files in the block's own order,
//!  and names the page's line and word positions safely.
//!  Captured from `package/git-policy/cli/bin/native-source-folder-move-reading-the-target-blocks.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { lineOf, readTargetBlocks, wordOf } from './native-source-folder-move-reading-the-target-blocks.ts';
//! ```

/// Import JavaScript's whitespace trimming for page rows.
use crate::rented_options_javascript_text::trim_javascript_whitespace;
/// Import the mover's refusal and shared error types.
use crate::source_move_model_error::SourceFolderMoveRefusalError;
/// What:
///  `SourceMoveError` is the one error shape this group's readers return,
///  carrying each underlying class's name and sentence.
///  Its sibling `RefusedFile` is one refused file rather than a whole error.
/// Why:
///  reading the target blocks file refuses a malformed page through this error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new SourceFolderMoveRefusalError(message);
/// ```
use crate::source_move_model_error::SourceMoveError;
/// Import the target block record the page writes.
use crate::source_move_model_records::TargetBlock;
/// What:
///  `TargetBlockFile` is one target-folder block file row with the sentence under it.
///  Its sibling `TargetBlock` is the whole block that holds those rows.
/// Why:
///  the page reader answers each block's files in this shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const file: TargetBlockFile = { name, sentence };
/// ```
use crate::source_move_model_records::TargetBlockFile;
/// Import the split-index record the report reader wraps.
use crate::source_placement::SplitIndexPlacement;
/// Import the line splitter matching JavaScript's `split('\n')`.
use crate::source_placement_text_lines::lines_of;
/// Import sorted maps for folder blocks.
use std::collections::BTreeMap;

/// The opening a block's job sentence stands behind,
/// closed in parentheses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const JOB_SENTENCE_OPENS = '(new folder of this round: ';
/// ```
const JOB_SENTENCE_OPENS: &str = "(new folder of this round: ";

/// The opening of a block's `uses/` row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const USES_ROW_OPENS = 'uses/ -> ';
/// ```
const USES_ROW_OPENS: &str = "uses/ -> ";

/// Whether one character belongs to ECMAScript's whitespace set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /\s/u.test(character);
/// ```
fn is_javascript_whitespace(character: char) -> bool {
    return matches!(
        character,
        '\u{0009}'
            | '\u{000A}'
            | '\u{000B}'
            | '\u{000C}'
            | '\u{000D}'
            | '\u{0020}'
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    );
}

/// What:
///  Each index a split answered,
///  with both path ends under the crate's root.
/// Why:
///  A report names each split index by its crate-root path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reportedIndexes({ splitIndexes }: { splitIndexes: readonly SplitIndexPlacement[] }): readonly SplitIndexPlacement[]
/// ```
pub fn reported_indexes(split_indexes: &[SplitIndexPlacement]) -> Vec<SplitIndexPlacement> {
    // Each index with both path ends prefixed under the crate's root.
    let mut reported: Vec<SplitIndexPlacement> = Vec::new();
    for split in split_indexes {
        reported.push(SplitIndexPlacement {
            source: format!("src/{}", split.source),
            target_folder: split.target_folder.clone(),
            target: format!("src/{}", split.target),
            module_path: split.module_path.clone(),
            text: split.text.clone(),
            carried: split.carried.clone(),
            reexported_names: split.reexported_names.clone(),
            old_paragraph: split.old_paragraph.clone(),
            old_note_after_the_list: split.old_note_after_the_list.clone(),
        });
    }
    return reported;
}

/// What:
///  One line of a text the caller split,
///  or a refusal naming the position.
/// Why:
///  Every page reader takes a checked line rather than indexing unchecked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lineOf({ lines, position }: { lines: readonly string[]; position: number }): string
/// ```
pub fn line_of(
    lines: &[String],
    position: usize,
) -> Result<String, SourceFolderMoveRefusalError> {
    return match lines.get(position) {
        Some(line) => Ok(line.clone()),
        None => Err(SourceFolderMoveRefusalError::new(format!(
            "a text the mover read holds no line {position}"
        ))),
    };
}

/// What:
///  One word of a line the caller cut,
///  or a refusal naming the line.
/// Why:
///  Both allow-list branches and the page reader check word positions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wordOf({ words, position }: { words: readonly string[]; position: number }): string
/// ```
pub fn word_of(
    words: &[String],
    position: usize,
) -> Result<String, SourceFolderMoveRefusalError> {
    return match words.get(position) {
        Some(word) => Ok(word.clone()),
        None => Err(SourceFolderMoveRefusalError::new(format!(
            "the line '{}' holds no word {position}",
            words.join(" ")
        ))),
    };
}

/// Whether one row is a block header,
/// and the folder name it spells.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /^ {2}(?<name>\S+)\/$/u.exec(line)?.groups?.name;
/// ```
fn header_name(line: &str) -> Option<String> {
    if !line.starts_with("  ") || !line.ends_with('/') {
        return None;
    }
    // The name between the two-space indent and the slash.
    let middle: &str = &line[2..line.len() - 1];
    if middle.is_empty() {
        return None;
    }
    for character in middle.chars() {
        if is_javascript_whitespace(character) {
            return None;
        }
    }
    return Some(middle.to_string());
}

/// One file-row name when the row has the file pattern,
/// or nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /^(?<name>\S+\.rs) {2}<- /u.exec(row)?.groups?.name;
/// ```
fn file_row_name(row: &str) -> Option<String> {
    // Where the leading non-whitespace token ends.
    let mut token_end: usize = row.len();
    for (index, character) in row.char_indices() {
        if is_javascript_whitespace(character) {
            token_end = index;
            break;
        }
    }
    // The leading token and the remainder after it.
    let token: &str = &row[..token_end];
    let remainder: &str = &row[token_end..];
    if !token.ends_with(".rs") || !remainder.starts_with("  <- ") {
        return None;
    }
    return Some(token.to_string());
}

/// Read one folder's block from the rows the page indents under its header.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blockOf({ rows }: { rows: readonly string[] }): TargetBlock
/// ```
fn block_of(rows: &[String]) -> TargetBlock {
    // The folder's job sentence, when a row writes one.
    let mut job_sentence: Option<String> = None;
    // The folders the `uses/` row names, when a row writes one.
    let mut uses_row: Option<Vec<String>> = None;
    // The file rows, each with its sentence line.
    let mut files: Vec<TargetBlockFile> = Vec::new();
    for (position, raw_row) in rows.iter().enumerate() {
        // The row without the page's indentation.
        let row: &str = trim_javascript_whitespace(raw_row.as_str());
        if row.starts_with(JOB_SENTENCE_OPENS) && row.ends_with(')') {
            job_sentence = Some(row[JOB_SENTENCE_OPENS.len()..row.len() - 1].to_string());
            continue;
        }
        if let Some(uses) = row.strip_prefix(USES_ROW_OPENS) {
            // Each folder name in the row, trimmed.
            let mut names: Vec<String> = Vec::new();
            for name in uses.split(',') {
                names.push(trim_javascript_whitespace(name).to_string());
            }
            uses_row = Some(names);
            continue;
        }
        if let Some(file_name) = file_row_name(row) {
            // The explanation line under the file row, or empty.
            let sentence: String = match rows.get(position + 1) {
                Some(next) => trim_javascript_whitespace(next.as_str()).to_string(),
                None => String::new(),
            };
            files.push(TargetBlockFile {
                name: file_name,
                sentence,
            });
        }
    }
    return TargetBlock {
        job_sentence,
        uses_row,
        files,
    };
}

/// What:
///  Each target folder's block read from the target tree's file-by-file page.
/// Why:
///  A block starts at a two-space folder header and runs while lines stay indented four spaces deeper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTargetBlocks({ path }: { path: string }): Promise<ReadonlyMap<string, TargetBlock>>
/// ```
pub fn read_target_blocks(
    path: &std::path::Path
) -> Result<BTreeMap<String, TargetBlock>, SourceMoveError> {
    // The page's whole text.
    let text: String = std::fs::read_to_string(path)?;
    // The page's lines, as JavaScript's `split('\n')` gives them.
    let lines: Vec<String> = lines_of(text.as_str());
    // Each folder's block keyed by the folder name.
    let mut blocks: BTreeMap<String, TargetBlock> = BTreeMap::new();
    let mut position: usize = 0;
    while position < lines.len() {
        // The line at this position, checked through the shared reader.
        let line: String = line_of(lines.as_slice(), position)?;
        let name_opt: Option<String> = header_name(line.as_str());
        let name: String = match name_opt {
            Some(found) => found,
            None => {
                position += 1;
                continue;
            }
        };
        // The block's rows, each line indented four spaces deep.
        let mut rows: Vec<String> = Vec::new();
        let mut deeper: usize = position + 1;
        while deeper < lines.len() {
            // The line at the deeper position.
            let deeper_line: String = line_of(lines.as_slice(), deeper)?;
            if !deeper_line.starts_with("    ") {
                break;
            }
            rows.push(deeper_line);
            deeper += 1;
        }
        blocks.insert(name, block_of(rows.as_slice()));
        position += 1;
    }
    return Ok(blocks);
}
