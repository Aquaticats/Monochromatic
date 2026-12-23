//! What:
//!  The `#[path]` values one moved file needs rewritten
//!  because the file each names ends in another folder after the move.
//! Why:
//!  An attribute names a sibling by its bare file name or by a path from the old folder,
//!  and a move changes the folder the attribute's file stands in.
//!  Captured from `native-source-folder-move-the-path-attributes-of-a-file.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { pathAttributeRewritesOf } from './native-source-folder-move-the-path-attributes-of-a-file.ts';
//! ```

/// Import the path rewrite record and longest-first sort.
use crate::source_move_path_lexing::sort_longest_first;
/// Import path helpers.
use crate::source_move_path_paths::{
    dirname,
    join_path,
    last_segment,
    relative_path,
};
/// Import the path rewrite record.
use crate::source_move_path_types::PathRewrite;
/// Import the placement record.
use crate::source_placement::FilePlacement;
/// Import the shared source-tree walk.
use crate::source_placement_reading_the_source_tree::source_tree_files;
/// Import paths for the crate root.
use std::path::Path;

/// The inputs one file's path-attribute rewrites are read from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathAttributeRewritesInput = { source: string; placements: readonly FilePlacement[]; text?: string; crateRoot?: string; sourceRoot?: string };
/// ```
pub struct PathAttributeRewritesInput<'a> {
    /// The file's path under the crate's root before the move.
    pub source: &'a str,
    /// Every file the move places.
    pub placements: &'a [FilePlacement],
    /// The file's own text,
    /// empty when no spelled path is read.
    pub text: &'a str,
    /// The crate's root when a spelled path is read from the tree.
    pub crate_root: Option<&'a Path>,
    /// The source root the crate's files stand below.
    pub source_root: &'a str,
}

/// What:
///  `attribute_pair` builds one path rewrite for a spelled attribute path,
///  leaving both optional whole-path flags unset.
/// Why:
///  a spelled attribute names one path exactly and never every target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { from, to };
/// ```
fn attribute_pair(
    from: String,
    to: String,
) -> PathRewrite {
    return PathRewrite {
        from,
        to,
        a_whole_path: None,
        a_list_of_every_target_folder: None,
    };
}

/// What:
///  `spelled_attribute_at` reads one spelled `#[path = ".../..."]` value at one byte offset.
/// Why:
///  a spelled path naming a folder is rewritten towards the folder it lands in,
///  and a bare file name beside the attribute is left to the module reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /#\[path = "([^"]*\/[^"]*)"\]/.exec(text.slice(at));
/// ```
fn spelled_attribute_at(
    text: &str,
    at: usize,
) -> Option<(String, usize)> {
    let opens: &str = "#[path = \"";
    if !crate::source_move_path_lexing::starts_with_at(text, at, opens) {
        return None;
    }
    let start: usize = at + opens.len();
    let close: usize = start + text[start..].find('"')?;
    let named: &str = &text[start..close];
    if !named.contains('/') {
        return None;
    }
    if text.as_bytes().get(close + 1) != Some(&b']') {
        return None;
    }
    return Some((named.to_string(), close + 2));
}

/// The `#[path]` values one moved file needs rewritten.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pathAttributeRewritesOf({ source, placements, text, crateRoot, sourceRoot });
/// ```
pub fn path_attribute_rewrites_of(
    input: &PathAttributeRewritesInput<'_>
) -> Result<Vec<PathRewrite>, std::io::Error> {
    let own_option: Option<&FilePlacement> = input.placements.iter().find(|placement| {
        return format!("src/{}", placement.source) == input.source
            || input.source.ends_with(&format!("/{}", placement.source));
    });
    let own: &FilePlacement = match own_option {
        Some(value) => value,
        None => return Ok(Vec::new()),
    };
    if own.source.ends_with("/mod.rs") {
        return Ok(Vec::new());
    }
    let own_folder: String = dirname(&own.target);
    let stood_in: String = dirname(&own.source);
    let mut rewrites: Vec<PathRewrite> = Vec::new();
    for sibling in input.placements {
        if sibling.source.ends_with("/mod.rs") {
            continue;
        }
        let value: String = relative_path(&own_folder, &sibling.target);
        let bare: String = last_segment(&sibling.source);
        let spelled: String = relative_path(&stood_in, &sibling.source);
        rewrites.push(attribute_pair(
            format!("#[path = \"{bare}\"]"),
            format!("#[path = \"{value}\"]"),
        ));
        if spelled != bare {
            rewrites.push(attribute_pair(
                format!("#[path = \"{spelled}\"]"),
                format!("#[path = \"{value}\"]"),
            ));
        }
    }
    rewrites.retain(|rewrite| return rewrite.from != rewrite.to);
    let mut spelled_pairs: Vec<PathRewrite> = Vec::new();
    if let Some(crate_root) = input.crate_root {
        let source_files: Vec<String> = source_tree_files(&crate_root.join("src"))?
            .iter()
            .map(|path| return path.to_string_lossy().replace('\\', "/"))
            .collect();
        let mut at: usize = 0;
        while at < input.text.len() {
            let found_option: Option<(String, usize)> = spelled_attribute_at(input.text, at);
            let (named, end): (String, usize) = match found_option {
                Some(value) => value,
                None => {
                    at += 1;
                    continue;
                }
            };
            at = end;
            if named.is_empty() {
                continue;
            }
            let file: String = last_segment(&named);
            let candidates: Vec<&String> = source_files
                .iter()
                .filter(|path| return last_segment(path) == file)
                .collect();
            if candidates.len() != 1 {
                continue;
            }
            let only: &String = candidates[0];
            let target: String = relative_path(
                &join_path(
                    &crate_root.to_string_lossy().replace('\\', "/"),
                    &format!("src/{}", input.source_root),
                ),
                only,
            );
            let placed: String = if input.source_root.is_empty() {
                target
            } else {
                format!("{}/{}", input.source_root, target)
            };
            spelled_pairs.push(attribute_pair(
                format!("#[path = \"{named}\"]"),
                format!("#[path = \"{}\"]", relative_path(&own_folder, &placed)),
            ));
        }
    }
    let mut all: Vec<PathRewrite> = spelled_pairs;
    all.extend(rewrites);
    sort_longest_first(&mut all);
    return Ok(all);
}
