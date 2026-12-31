//! What:
//!  The folder-and-module pair of every name a moved file's `#[path]` line declares.
//! Why:
//!  The placement table is keyed by the file stem,
//!  and a file whose own name is the stem of the file a `#[path]` line names
//!  is declared under the name the line gives.
//!  Captured from `native-source-folder-move-the-path-attributes-a-file-declares.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { declaredPairsOfThePlacedFiles } from './native-source-folder-move-the-path-attributes-a-file-declares.ts';
//! ```

/// Import the test for a character JavaScript trims.
use monochromatic_javascript_text::is_javascript_whitespace as is_js_whitespace;

/// Import missing-file text reading.
use crate::source_move_path_file_reading::text_or_nothing;
/// Import byte starts-with scanning.
use crate::source_move_path_lexing::starts_with_at;
/// Import path helpers.
use crate::source_move_path_paths::{
    dirname,
    folder_path_of_placement,
    module_path_of_folder,
};
/// Import the path rewrite record.
use crate::source_move_path_types::PathRewrite;
/// Import the placement records.
use crate::source_placement::{
    FilePlacement,
    PlacementAnswer,
};
/// Import paths for the crate root.
use std::path::Path;

/// What:
///  `DeclaredModule` is one `#[path = "..."] mod name;` declaration read from a source text:
///  the file it names,
///  the module name and where the declaration ends.
///  Its sibling `attribute_at` reads a spelled path attribute without a module declaration.
/// Why:
///  the module reader matches each declared name to its file and resumes after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DeclaredModule = { file: string; name: string; end: number };
/// ```
struct DeclaredModule {
    /// The file name the attribute gives,
    /// which ends in `.rs` or the declaration is skipped.
    file: String,
    /// The module name the declaration gives,
    /// matched against the name a caller asks for.
    name: String,
    /// Where the declaration ends in the text,
    /// which the scan moves to after reading it.
    end: usize,
}

/// What:
///  `declaration_at` reads one `#[path] mod` declaration at one byte offset.
/// Why:
///  the module reader builds declared pairs from these declarations and skips any text that is not one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /#\[path = "([^"]+\.rs)"\]\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+([A-Za-z0-9_]+);/.exec(text.slice(at));
/// ```
fn declaration_at(
    text: &str,
    at: usize,
) -> Option<DeclaredModule> {
    let opens: &str = "#[path = \"";
    if !starts_with_at(text, at, opens) {
        return None;
    }
    let file_start: usize = at + opens.len();
    let close: usize = file_start + text[file_start..].find('"')?;
    let file: &str = &text[file_start..close];
    if !file.ends_with(".rs") {
        return None;
    }
    if text.as_bytes().get(close + 1) != Some(&b']') {
        return None;
    }
    let mut cursor: usize = after_spaces(text, close + 2);
    if starts_with_at(text, cursor, "pub") {
        cursor += "pub".len();
        if text.as_bytes().get(cursor) == Some(&b'(') {
            let paren_close: usize = cursor + text[cursor..].find(')')?;
            cursor = after_spaces(text, paren_close + 1);
        } else {
            let after_pub: usize = after_spaces(text, cursor);
            if after_pub == cursor {
                return None;
            }
            cursor = after_pub;
        }
    }
    if !starts_with_at(text, cursor, "mod ") {
        return None;
    }
    cursor += "mod ".len();
    let name_start: usize = cursor;
    while text
        .as_bytes()
        .get(cursor)
        .is_some_and(|byte| return byte.is_ascii_alphanumeric() || *byte == b'_')
    {
        cursor += 1;
    }
    if cursor == name_start || text.as_bytes().get(cursor) != Some(&b';') {
        return None;
    }
    return Some(DeclaredModule {
        file: file.to_string(),
        name: text[name_start..cursor].to_string(),
        end: cursor + 1,
    });
}

/// What:
///  `after_spaces` advances past JavaScript whitespace characters starting at one byte offset.
/// Why:
///  a declaration written with spaces between its attribute and `mod` is still a declaration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let cursor = at; while (/\s/.test(text[cursor])) cursor++;
/// ```
fn after_spaces(
    text: &str,
    at: usize,
) -> usize {
    let mut cursor: usize = at;
    for character in text[at..].chars() {
        if !is_js_whitespace(character) {
            break;
        }
        cursor += character.len_utf8();
    }
    return cursor;
}

/// Every pair a moved file's `#[path]` line declares under a name other than its file's stem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// declaredPairsOfThePlacedFiles({ crateRoot, answer, placements, sourceRoot });
/// ```
pub fn declared_pairs_of_the_placed_files(
    crate_root: &Path,
    answer: &PlacementAnswer,
    placements: &[FilePlacement],
    source_root: &str,
) -> Result<Vec<PathRewrite>, std::io::Error> {
    let mut declaring_files: Vec<String> = Vec::new();
    for placement in placements {
        if !declaring_files.contains(&placement.source) {
            declaring_files.push(placement.source.clone());
        }
    }
    for split in &answer.split_indexes {
        if !declaring_files.contains(&split.source) {
            declaring_files.push(split.source.clone());
        }
    }
    let mut declared_pairs: Vec<PathRewrite> = Vec::new();
    for declaring_path in &declaring_files {
        if !declaring_path.ends_with(".rs") {
            continue;
        }
        let full_path = crate_root.join("src").join(declaring_path);
        let declaring: String = match text_or_nothing(&full_path)? {
            Some(text) => text,
            None => continue,
        };
        let declaring_folder: String = module_path_of_folder(&dirname(declaring_path), source_root)
            .split('/')
            .collect::<Vec<&str>>()
            .join("::");
        let mut at: usize = 0;
        while at < declaring.len() {
            let found_option: Option<DeclaredModule> = declaration_at(&declaring, at);
            let declaration: DeclaredModule = match found_option {
                Some(value) => value,
                None => {
                    at += 1;
                    continue;
                }
            };
            at = declaration.end;
            let expected: String = format!("src/{}/{}", dirname(declaring_path), declaration.file);
            let target_option: Option<&FilePlacement> = placements
                .iter()
                .find(|one| return format!("src/{}", one.source) == expected);
            let target: &FilePlacement = match target_option {
                Some(value) => value,
                None => continue,
            };
            if target.module == declaration.name {
                continue;
            }
            declared_pairs.push(PathRewrite {
                from: format!("{declaring_folder}::{}", declaration.name),
                to: format!("{}::{}", folder_path_of_placement(target), declaration.name),
                a_whole_path: None,
                a_list_of_every_target_folder: None,
            });
        }
    }
    return Ok(declared_pairs);
}
