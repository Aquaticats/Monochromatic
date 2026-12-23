//! What:
//!  The files and sentences one target folder holds after a move,
//!  and the helpers that merge an index into a standing one.
//! Why:
//!  The one-target,
//!  split-folder and planning modules all read the same file facts and list sentences;
//!  keeping them here gives the caller one typed boundary to replace with the shared move model.
//!  Captured from `package/git-policy/cli/bin/native-source-folder-move-the-files-a-target-folder-holds.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { filesOfTargetFolder, filesStandingBeside, mergedIndex, namesOfBlock, sentenceOfBlock, testOnlyNamesOf } from './native-source-folder-move-the-files-a-target-folder-holds.ts';
//! ```

/// Import the narrow records and refusal type.
use crate::source_move_index_files_and_paths::{
    dirname,
    is_a_test_file,
    last_segment,
    read_text_or_missing,
};
/// What:
///  The index family's records:
///  `IndexReport` is what the move did to one index,
///  `SourceMoveIndexError` is the index group's refusal,
///  `TargetBlock` is one target folder's block in the target-tree page,
///  and `TargetFolderFile` is one file of that block.
///  Their sibling the model report records hold the same facts after conversion.
/// Why:
///  this reader answers the index reports for the target folders' files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report: IndexReport = { path, blockOrder, writtenOrder, wroteList };
/// ```
use crate::source_move_index_types::{
    IndexReport,
    SourceMoveIndexError,
    TargetBlock,
    TargetFolderFile,
};
/// Import the shared placement record.
use crate::source_placement::FilePlacement;
/// Import sets for mounted test-only files and written names.
use std::collections::BTreeSet;
/// Import path types for fixture reads.
use std::path::Path;

/// The count of lines a `#[cfg(test)]` gate may mount its file on.
const LINES_A_GATE_MOUNTS_ON: usize = 3;

/// The marker a test-only gate writes above the declaration it mounts.
const TEST_GATE: &str = "#[cfg(test)]";

/// The opening of a `#[path]` attribute.
const PATH_ATTRIBUTE_OPENING: &str = "#[path = \"";

/// The one file a `#[cfg(test)]` gate mounts on the lines below it,
/// or empty when none stands within the gate's reach.
fn mounted_file_under_gate(
    lines: &[String],
    gate_at: usize,
) -> Option<String> {
    // The mounted name being read.
    let mut mounted: String = String::new();
    let limit: usize = gate_at + LINES_A_GATE_MOUNTS_ON;
    // The line position below the gate.
    let mut next: usize = gate_at + 1;
    while next < lines.len() && next <= limit {
        // The line without its outer spaces.
        let line: &str = lines[next].trim();
        if let Some(rest) = line.strip_prefix(PATH_ATTRIBUTE_OPENING)
            && let Some(value) = rest.strip_suffix("\"]")
            && !value.is_empty()
            && !value.contains('"')
        {
            let path_only: &str = value;
            mounted = last_segment(path_only);
            next += 1;
            continue;
        }
        if let Some(module) = module_name_declared_by(line) {
            if mounted.is_empty() {
                mounted = format!("{module}.rs");
            }
            break;
        }
        if !line.starts_with("#[") {
            break;
        }
        next += 1;
    }
    if mounted.is_empty() {
        return None;
    }
    return Some(mounted);
}

/// The module name one trimmed line declares with a `mod` keyword,
/// when the line is a plain module declaration.
fn module_name_declared_by(line: &str) -> Option<String> {
    // The line without a trailing semicolon,
    // which every module declaration carries.
    let rest: &str = line.strip_suffix(';')?;
    // The trimmed declaration body.
    let body: &str = rest.trim();
    // The declaration after an optional visibility prefix.
    let after_visibility: &str = if let Some(after_pub) = body.strip_prefix("pub") {
        let after_paren: &str = if after_pub.starts_with('(') {
            let close: usize = after_pub.find(')')?;
            &after_pub[close + 1..]
        } else {
            after_pub
        };
        let mut characters = after_paren.chars();
        match characters.next() {
            Some(character) if character.is_whitespace() => {}
            _ => return None,
        }
        after_paren.trim_start_matches(|character: char| return character.is_whitespace())
    } else {
        body
    };
    let name: &str = after_visibility.strip_prefix("mod ")?;
    if name.contains(char::is_whitespace) {
        return None;
    }
    if name.is_empty() {
        return None;
    }
    for character in name.chars() {
        if !(character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_') {
            return None;
        }
    }
    return Some(name.to_string());
}

/// Every file one `#[cfg(test)]` declaration mounts,
/// keyed by the folder the mounting file stands in and the file's name.
pub fn test_only_names_of(texts: &std::collections::BTreeMap<String, String>) -> BTreeSet<String> {
    // Each mounted file's path.
    let mut names: BTreeSet<String> = BTreeSet::new();
    for (path, text) in texts {
        if !path.ends_with(".rs") || is_a_test_file(path) {
            continue;
        }
        // The mounting file's lines.
        let lines: Vec<String> = text.split('\n').map(String::from).collect();
        for at in 0..lines.len() {
            if lines[at].trim() != TEST_GATE {
                continue;
            }
            if let Some(mounted) = mounted_file_under_gate(&lines, at) {
                names.insert(format!("{}/{mounted}", dirname(path)));
            }
        }
    }
    return names;
}

/// The files one target folder holds after the move,
/// each with the module it declares then.
pub fn files_of_target_folder(
    placements: &[FilePlacement],
    new_source_text: &std::collections::BTreeMap<String, String>,
    target: &str,
    test_only: &BTreeSet<String>,
) -> Vec<TargetFolderFile> {
    // The target folder's files in placement order.
    let mut files: Vec<TargetFolderFile> = Vec::new();
    for placement in placements {
        if placement.target_folder != target {
            continue;
        }
        if placement.target.ends_with("/mod.rs") {
            continue;
        }
        if placement.target_module.ends_with("_tests") || placement.target_module.ends_with("_test")
        {
            continue;
        }
        // The mounted path the test-only set keys by.
        let mounted_path: String = format!(
            "src/{}/{}",
            dirname(&placement.source),
            last_segment(&placement.target)
        );
        if test_only.contains(&mounted_path) {
            continue;
        }
        // The file's text after the move,
        // or an empty text when the map names none.
        let text: String = new_source_text
            .get(&format!("src/{}", placement.source))
            .cloned()
            .unwrap_or_default();
        files.push(TargetFolderFile {
            name: last_segment(&placement.target),
            module: placement.target_module.clone(),
            text,
        });
    }
    return files;
}

/// The files an index standing at a target folder lists that still stand beside it.
pub fn files_standing_beside(
    crate_root: &Path,
    folder_path: &str,
    listed: &[String],
    writing: &BTreeSet<String>,
) -> Result<Vec<TargetFolderFile>, SourceMoveIndexError> {
    // The listed files this move does not write.
    let mut files: Vec<TargetFolderFile> = Vec::new();
    for name in listed {
        if writing.contains(name) {
            continue;
        }
        // The file's text beside the standing index.
        let text: Option<String> = read_text_or_missing(&crate_root.join(folder_path).join(name))?;
        if let Some(found) = text {
            files.push(TargetFolderFile {
                name: name.clone(),
                module: name.strip_suffix(".rs").unwrap_or(name).to_string(),
                text: found,
            });
        }
    }
    return Ok(files);
}

/// One text without the newlines and carriage returns it ends with.
fn without_trailing_newlines(text: &str) -> String {
    // The end position walked back over trailing line endings.
    let mut end: usize = text.len();
    while end > 0 {
        let last: u8 = text.as_bytes()[end - 1];
        if last != b'\n' && last != b'\r' {
            break;
        }
        end -= 1;
    }
    return text[..end].to_string();
}

/// One standing index with the lines a split carried appended after it.
pub fn merged_index(
    standing: &str,
    carried: &[String],
) -> String {
    if carried.is_empty() {
        return standing.to_string();
    }
    // The standing index without its trailing line endings.
    let head: String = without_trailing_newlines(standing);
    return format!("{head}\n\n{}\n", carried.join("\n"));
}

/// The names one target tree block lists,
/// in the order it lists them.
pub fn names_of_block(block: Option<&TargetBlock>) -> Vec<String> {
    let found: &TargetBlock = match block {
        Some(block_value) => block_value,
        None => return Vec::new(),
    };
    return found
        .files
        .iter()
        .map(|row| return row.name.clone())
        .collect();
}

/// The sentence the target tree's block gives one file,
/// and an empty text when it gives none.
pub fn sentence_of_block(
    block: Option<&TargetBlock>,
    name: &str,
) -> String {
    let found: &TargetBlock = match block {
        Some(block_value) => block_value,
        None => return String::new(),
    };
    for row in &found.files {
        if row.name == name {
            return row.sentence.clone();
        }
    }
    return String::new();
}

/// Build one index report from its path,
/// block,
/// written order and list-written flag.
pub fn index_report(
    path: String,
    block: Option<&TargetBlock>,
    written_order: Vec<String>,
    wrote_list: bool,
) -> IndexReport {
    return IndexReport {
        path,
        block_order: names_of_block(block),
        written_order,
        wrote_list,
        job_sentence: block.and_then(|value| return value.job_sentence.clone()),
        uses_row: block.and_then(|value| return value.uses_row.clone()),
    };
}
