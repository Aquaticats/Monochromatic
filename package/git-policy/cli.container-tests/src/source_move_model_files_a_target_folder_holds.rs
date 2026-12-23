//! What:
//!  The files one target folder holds after the move and the block helpers that read them.
//! Why:
//!  A target folder's index order reads each placed file's name,
//!  module and text,
//!  while test-only files and mounted sidecars stay out of the folder list.
//!  Captured from `package/git-policy/cli/bin/native-source-folder-move-the-files-a-target-folder-holds.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { filesOfTargetFolder, testOnlyNamesOf } from './native-source-folder-move-the-files-a-target-folder-holds.ts';
//! ```

/// Import the placement records the folder list reads.
use crate::source_placement::FilePlacement;
/// Import the boundary traits for the test predicate and file reads.
use crate::source_move_model_boundaries::ReadsTextOrNothing;
/// What:
///  `TestFileNames` answers whether one path is a file only tests compile.
///  Its sibling `ReadsTextOrNothing` reads the file text the check examines.
/// Why:
///  the target folder's file list leaves the test-only files apart when the move mounts them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const onlyTests = isATestFile(path);
/// ```
use crate::source_move_model_boundaries::TestFileNames;
/// Import the Node dirname and last-segment helpers.
use crate::source_move_model_node_paths::node_join;
/// What:
///  `last_segment` is the final slash-separated segment of one path.
///  Its sibling `dirname_of` is the folder part of that path instead.
/// Why:
///  the file list matches each file against the names the target block lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const name = path.slice(path.lastIndexOf('/') + 1);
/// ```
use crate::source_move_model_path_of_each_move::last_segment;
/// What:
///  `dirname_of` is the directory part of one forward-slash path.
///  Its sibling `last_segment` is the file name part instead.
/// Why:
///  the file list keys the files of one target folder by that folder path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = dirname(path);
/// ```
use crate::source_placement_reading_where_a_file_stands::dirname_of;
/// What:
///  `TargetBlock` is one target folder's block of the target tree's file-by-file page,
///  with its job sentence,
///  uses row and files.
///  Its sibling `TargetFolderFile` is one file of that block after the move.
/// Why:
///  the list looks each target folder up in its block to name the files it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const block: TargetBlock = blocks.get(target);
/// ```
use crate::source_move_model_records::TargetBlock;
/// What:
///  `TargetFolderFile` is one file of a target folder after the move,
///  with its name,
///  module and rewritten text.
///  Its sibling `TargetBlockFile` is one row of the target tree's page instead.
/// Why:
///  the file list answers each file of the target folder in this shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const file: TargetFolderFile = { name, module, text };
/// ```
use crate::source_move_model_records::TargetFolderFile;
/// Import JavaScript's whitespace trimming for Rust source lines.
use crate::rented_options_javascript_text::trim_javascript_whitespace;
/// Import the line splitter matching JavaScript's `split('\n')`.
use crate::source_placement_text_lines::lines_of;
/// Import sorted maps and sets for texts and names.
use std::collections::BTreeMap;
/// What:
///  `BTreeSet` is a sorted set of names the target folder already holds.
///  Its sibling `HashSet` would give those names no stable order.
/// Why:
///  the file list keeps each written name once while it lists them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const written = new Set<string>();
/// ```
use std::collections::BTreeSet;

/// The count of lines a `#[cfg(test)]` gate may mount its file on,
/// declaration included.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LINES_A_GATE_MOUNTS_ON = 3;
/// ```
const LINES_A_GATE_MOUNTS_ON: usize = 3;

/// The inputs of the target-folder file list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FilesOfTargetFolderInput = { placements; newSourceText; target; testOnly };
/// ```
pub struct FilesOfTargetFolderInput<'a> {
    /// The files this move places.
    pub placements: &'a [FilePlacement],
    /// Every source file's text after the move.
    pub new_source_text: &'a BTreeMap<String, String>,
    /// The target folder's own name.
    pub target: &'a str,
    /// The files a test gate mounts,
    /// keyed by their standing crate path.
    pub test_only: &'a BTreeSet<String>,
}

/// What:
///  The files one target folder holds after the move,
///  each with its module.
/// Why:
///  A test file is no entry of an index's list,
///  so the folder's own controls stand out of the order the list reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function filesOfTargetFolder(input: FilesOfTargetFolderInput): readonly TargetFolderFile[]
/// ```
pub fn files_of_target_folder(
    input: &FilesOfTargetFolderInput<'_>,
) -> Vec<TargetFolderFile> {
    // Each placed file of this target folder that is no index or test-only file.
    let mut here: Vec<&FilePlacement> = Vec::new();
    for placement in input.placements {
        if placement.target_folder != input.target {
            continue;
        }
        if placement.target.ends_with("/mod.rs") {
            continue;
        }
        if placement.target_module.ends_with("_tests")
            || placement.target_module.ends_with("_test")
        {
            continue;
        }
        // The standing path a test-only gate would mount this file from.
        let mounted_name: String = format!(
            "src/{}/{}",
            dirname_of(placement.source.as_str()),
            last_segment(placement.target.as_str())
        );
        if input.test_only.contains(&mounted_name) {
            continue;
        }
        here.push(placement);
    }
    // Each kept file with its name, module and rewritten text.
    let mut files: Vec<TargetFolderFile> = Vec::new();
    for placement in here {
        // The crate-root path the placement's source text is keyed by.
        let source_key: String = format!("src/{}", placement.source);
        // The rewritten text, or empty when the move wrote none.
        let text: String = match input.new_source_text.get(&source_key) {
            Some(found) => found.clone(),
            None => String::new(),
        };
        files.push(TargetFolderFile {
            name: last_segment(placement.target.as_str()),
            module: placement.target_module.clone(),
            text,
        });
    }
    return files;
}

/// The inputs of the standing-index file list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FilesStandingBesideInput = { crateRoot; folderPath; listed; writing };
/// ```
pub struct FilesStandingBesideInput<'a> {
    /// The crate's root.
    pub crate_root: &'a str,
    /// The folder's path under the crate's root.
    pub folder_path: &'a str,
    /// The names the standing index lists.
    pub listed: &'a [String],
    /// The names this move writes.
    pub writing: &'a BTreeSet<String>,
}

/// What:
///  The files an index standing at a target folder lists that still stand beside it.
/// Why:
///  A standing index belongs to earlier moves,
///  so its list names files whose text tells the merged order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function filesStandingBeside(input: FilesStandingBesideInput): Promise<readonly TargetFolderFile[]>
/// ```
pub fn files_standing_beside(
    input: &FilesStandingBesideInput<'_>,
    reader: &dyn ReadsTextOrNothing,
) -> Result<Vec<TargetFolderFile>, std::io::Error> {
    // The names this move does not write, read beside the standing index.
    let mut names: Vec<String> = Vec::new();
    for name in input.listed {
        if !input.writing.contains(name) {
            names.push(name.clone());
        }
    }
    // Each file that stands there, with its module name.
    let mut files: Vec<TargetFolderFile> = Vec::new();
    for name in names {
        // The file's path under the crate's root.
        let path_text: String = node_join(&[
            input.crate_root,
            input.folder_path,
            name.as_str(),
        ]);
        // The file's text, or nothing when the kernel says it is absent.
        let text: Option<String> = reader.text_or_nothing(std::path::Path::new(path_text.as_str()))?;
        let found: String = match text {
            Some(value) => value,
            None => continue,
        };
        files.push(TargetFolderFile {
            module: strip_rust_extension(name.as_str()),
            name,
            text: found,
        });
    }
    return Ok(files);
}

/// What:
///  The names one target tree block lists,
///  in the block's own order.
/// Why:
///  An index report compares its written list with the block's order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namesOfBlock({ block }: { block?: TargetBlock }): readonly string[]
/// ```
pub fn names_of_block(block: Option<&TargetBlock>) -> Vec<String> {
    let found: &TargetBlock = match block {
        Some(value) => value,
        None => return Vec::new(),
    };
    // Each file name the block lists.
    let mut names: Vec<String> = Vec::new();
    for row in &found.files {
        names.push(row.name.clone());
    }
    return names;
}

/// What:
///  The sentence the target tree's block gives one file,
///  or empty.
/// Why:
///  A new index opens with the sentence its file row carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sentenceOfBlock({ block, name }: { block?: TargetBlock; name: string }): string
/// ```
pub fn sentence_of_block(
    block: Option<&TargetBlock>,
    name: &str,
) -> String {
    let found: &TargetBlock = match block {
        Some(value) => value,
        None => return String::new(),
    };
    for row in &found.files {
        if row.name == name {
            return row.sentence.clone();
        }
    }
    return String::new();
}

/// What:
///  The position after one text's last character that is no newline.
/// Why:
///  `withoutTrailingNewlines` cuts a standing index before appending carried lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function afterTheTextsLastLine({ text }: { text: string }): number
/// ```
fn after_the_texts_last_line(text: &str) -> usize {
    // The position being read, which every trailing newline moves back.
    let mut end: usize = text.len();
    let bytes: &[u8] = text.as_bytes();
    while end > 0 && (bytes[end - 1] == b'\n' || bytes[end - 1] == b'\r') {
        end -= 1;
    }
    return end;
}

/// One text without the newlines it ends with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutTrailingNewlines({ text }: { text: string }): string
/// ```
fn without_trailing_newlines(text: &str) -> String {
    return text[..after_the_texts_last_line(text)].to_string();
}

/// One file's name without `.rs`,
/// which is the module it declares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stripRustExtension({ name }: { name: string }): string
/// ```
fn strip_rust_extension(name: &str) -> String {
    return match name.strip_suffix(".rs") {
        Some(stem) => stem.to_string(),
        None => name.to_string(),
    };
}

/// What:
///  One index standing at a target folder with the items a split carried after it.
/// Why:
///  The standing index keeps its top doc and list,
///  then one blank line and the carried items.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mergedIndex({ standing, carried }: { standing: string; carried: readonly string[] }): string
/// ```
pub fn merged_index(
    standing: &str,
    carried: &[String],
) -> String {
    if carried.is_empty() {
        return standing.to_string();
    }
    // The standing index without its trailing newlines.
    let head: String = without_trailing_newlines(standing);
    return format!("{head}\n\n{}\n", carried.join("\n"));
}

/// Whether one trimmed line is a `#[path = "..."]` attribute,
/// and its value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /^#\[path = "(?<path>[^"]+)"\]$/u.exec(line)?.groups?.path;
/// ```
fn path_attribute_value(line: &str) -> Option<String> {
    let opens: &str = "#[path = \"";
    let closes: &str = "\"]";
    if !line.starts_with(opens) || !line.ends_with(closes) {
        return None;
    }
    // The quoted path between the attribute's markers.
    let inner: &str = &line[opens.len()..line.len() - closes.len()];
    if inner.is_empty() || inner.contains('"') {
        return None;
    }
    return Some(inner.to_string());
}

/// Whether one trimmed line declares a module,
/// and its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /^(?:pub(?:\([^)]*\))?\s+)?mod (?<module>[a-z0-9_]+);$/u.exec(line)?.groups?.module;
/// ```
fn module_declaration_name(line: &str) -> Option<String> {
    // The declaration after its optional visibility.
    let after_visibility: &str = if line.starts_with("pub") {
        // Where the visibility word ends.
        let mut at: usize = "pub".len();
        if line[at..].starts_with('(') {
            // Where the visibility's closing parenthesis stands.
            let offset: usize = line[at..].find(')')?;
            at = at + offset + 1;
        }
        // The visibility must be followed by at least one JavaScript whitespace.
        let bytes_chars: Vec<(usize, char)> = line[at..].char_indices().collect();
        let mut saw_whitespace: bool = false;
        let mut skip: usize = at;
        for (offset, character) in bytes_chars {
            if is_whitespace(character) {
                saw_whitespace = true;
                skip = at + offset + character.len_utf8();
            } else {
                break;
            }
        }
        if !saw_whitespace {
            return None;
        }
        &line[skip..]
    } else {
        line
    };
    // The rest after the `mod ` keyword.
    let rest: &str = after_visibility.strip_prefix("mod ")?;
    if !rest.ends_with(';') {
        return None;
    }
    // The module name the declaration writes.
    let name: &str = &rest[..rest.len() - 1];
    if name.is_empty() {
        return None;
    }
    for character in name.chars() {
        let allowed: bool = character.is_ascii_lowercase()
            || character.is_ascii_digit()
            || character == '_';
        if !allowed {
            return None;
        }
    }
    return Some(name.to_string());
}

/// Whether one character is ECMAScript whitespace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /\s/u.test(character);
/// ```
fn is_whitespace(character: char) -> bool {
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
            | '\u{2000}'..='\u{200A}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202F}'
            | '\u{205F}'
            | '\u{3000}'
            | '\u{FEFF}'
    );
}

/// What:
///  Every file one `#[cfg(test)]` declaration mounts,
///  keyed by its mounting folder.
/// Why:
///  A sidecar a production file mounts under a test gate is no module of the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function testOnlyNamesOf({ texts }: { texts: ReadonlyMap<string, string> }): ReadonlySet<string>
/// ```
pub fn test_only_names_of(
    texts: &BTreeMap<String, String>,
    test_files: &dyn TestFileNames,
) -> BTreeSet<String> {
    // Each file a test-only declaration mounts.
    let mut names: BTreeSet<String> = BTreeSet::new();
    for (path, text) in texts {
        if !path.ends_with(".rs") || test_files.is_a_test_file(path.as_str()) {
            continue;
        }
        // The file's lines, which the gate and declaration stand in.
        let lines: Vec<String> = lines_of(text.as_str());
        for at in 0..lines.len() {
            if trim_javascript_whitespace(lines[at].as_str()) != "#[cfg(test)]" {
                continue;
            }
            // The file the gate mounts, empty when none is seen.
            let mut mounted: String = String::new();
            let mut next: usize = at + 1;
            while next < lines.len() && next <= at + LINES_A_GATE_MOUNTS_ON {
                // The line under the gate without its surrounding spaces.
                let line: &str = trim_javascript_whitespace(lines[next].as_str());
                if let Some(path_attribute) = path_attribute_value(line) {
                    mounted = match path_attribute.rsplit('/').next() {
                        Some(name) => name.to_string(),
                        None => String::new(),
                    };
                    next += 1;
                    continue;
                }
                if let Some(module) = module_declaration_name(line) {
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
            if !mounted.is_empty() {
                names.insert(format!("{}/{}", dirname_of(path.as_str()), mounted));
            }
        }
    }
    return names;
}
