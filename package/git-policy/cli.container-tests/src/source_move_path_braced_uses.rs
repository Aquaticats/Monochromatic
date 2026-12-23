//! What:
//!  The rewrites one braced `use` item needs whose leaves leave the old folder.
//! Why:
//!  A braced item names the folder once and its leaves below it,
//!  so the prefix follows the folder when every leaf lands in one target folder.
//!  Captured from `native-source-folder-move-includes-and-path-attributes.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { bracedUseRewritesOf } from './native-source-folder-move-includes-and-path-attributes.ts';
//! ```

/// Import the longest-first rewrite sort.
use crate::source_move_path_lexing::sort_longest_first;
/// Import the folder path helper.
use crate::source_move_path_paths::folder_path_of_placement;
/// Import the path rewrite and refusal records.
use crate::source_move_path_types::{
    PathRewrite,
    SourceMovePathRefusal,
};
/// Import the shared placement record.
use crate::source_placement::FilePlacement;

/// What:
///  `BracedMatch` is one braced crate path found in a file text:
///  its prefix through the opening brace,
///  its leaves and where it ends.
///  Its sibling a bare `(String, String)` pair would lose the end offset the scan needs.
/// Why:
///  the scan resumes after that offset and rewrites only the leaves that moved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BracedMatch = { prefix: string; leaves: string; end: number };
/// ```
struct BracedMatch {
    /// The path text through the opening brace,
    /// which the rewrite copies while the leaves differ.
    prefix: String,
    /// The leaves named between the braces,
    /// split on commas to see which leaves leave the old folder.
    leaves: String,
    /// Where the match ends after the closing brace,
    /// which the scan moves to so one brace is matched once.
    end: usize,
}

/// What:
///  `is_chain_of_segments` says whether one text between `crate` and a folder brace is zero or more `::name` segments.
///  Its sibling `braced_match_at` is the scan that calls it.
/// Why:
///  the scan must not match a longer path that only ends in the same folder name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /^(::[A-Za-z_][A-Za-z0-9_]*)*$/.test(text);
/// ```
fn is_chain_of_segments(text: &str) -> bool {
    let bytes: &[u8] = text.as_bytes();
    let mut at: usize = 0;
    while at < bytes.len() {
        if bytes.get(at) != Some(&b':') || bytes.get(at + 1) != Some(&b':') {
            return false;
        }
        at += 2;
        let start: usize = at;
        if !bytes
            .get(at)
            .is_some_and(|byte| return byte.is_ascii_alphabetic() || *byte == b'_')
        {
            return false;
        }
        at += 1;
        while bytes
            .get(at)
            .is_some_and(|byte| return byte.is_ascii_alphanumeric() || *byte == b'_')
        {
            at += 1;
        }
        if at == start {
            return false;
        }
    }
    return true;
}

/// What:
///  `braced_match_at` reads one braced crate item naming the old folder at or after one byte offset.
///  Its sibling `is_chain_of_segments` checks the chain in front of the brace.
/// Why:
///  each braced item the file writes needs its leaves rewritten,
///  and the scan answers the next place to resume or none when no more stand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const at = text.indexOf(`::${oldFolder}::{`, from); if (at === -1) return undefined; return { prefix, leaves, end };
/// ```
fn braced_match_at(
    text: &str,
    search_from: usize,
    old_folder: &str,
) -> Option<BracedMatch> {
    let mut from: usize = search_from;
    while from < text.len() {
        let crate_at: usize = text[from..].find("crate")? + from;
        let after_crate: usize = crate_at + "crate".len();
        let needle: String = format!("::{old_folder}::{{");
        let mut scan: usize = after_crate;
        while let Some(offset) = text[scan..].find(&needle) {
            let position: usize = scan + offset;
            if is_chain_of_segments(&text[after_crate..position]) {
                let leaves_start: usize = position + needle.len();
                if let Some(close_offset) = text[leaves_start..].find('}') {
                    let close: usize = leaves_start + close_offset;
                    return Some(BracedMatch {
                        prefix: text[crate_at..leaves_start].to_string(),
                        leaves: text[leaves_start..close].to_string(),
                        end: close + 1,
                    });
                }
            }
            scan = position + 2;
            if scan >= text.len() {
                break;
            }
        }
        from = crate_at + 1;
    }
    return None;
}

/// The rewrites one braced `use` item needs whose leaves leave the old folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// bracedUseRewritesOf({ text, source, oldFolder, placements, theFolderGoes });
/// ```
pub fn braced_use_rewrites_of(
    text: &str,
    source: &str,
    old_folder: &str,
    placements: &[FilePlacement],
    the_folder_goes: bool,
) -> Result<Vec<PathRewrite>, SourceMovePathRefusal> {
    if the_folder_goes {
        return Ok(Vec::new());
    }
    let mut rewrites: Vec<PathRewrite> = Vec::new();
    let mut search_from: usize = 0;
    while search_from < text.len() {
        let matched: Option<BracedMatch> = braced_match_at(text, search_from, old_folder);
        let item: BracedMatch = match matched {
            Some(value) => value,
            None => break,
        };
        search_from = item.end;
        let leaves: Vec<String> = item
            .leaves
            .split(',')
            .map(|leaf| return leaf.trim().to_string())
            .filter(|leaf| return !leaf.is_empty())
            .collect();
        let mut targets: Vec<String> = Vec::new();
        for leaf in &leaves {
            let module: String = leaf.split("::").next().unwrap_or("").trim().to_string();
            let placement: Option<&FilePlacement> = placements
                .iter()
                .find(|one| return one.module == module && !one.source.ends_with("/mod.rs"));
            let target: String = match placement {
                Some(one) => one.target_folder.clone(),
                None => old_folder.to_string(),
            };
            if !targets.contains(&target) {
                targets.push(target);
            }
        }
        if targets.len() == 1 && targets[0] == old_folder {
            continue;
        }
        if targets.len() != 1 {
            let item_text: String = format!("{}{}}}", item.prefix, leaves.join(", "));
            return Err(SourceMovePathRefusal {
                message: format!(
                    "'{source}' names the braced item '{item_text}', whose leaves land in {} folders ({}): a braced item names one folder, so it is split by hand before this move",
                    targets.len(),
                    targets.join(", ")
                ),
            });
        }
        let only: &String = &targets[0];
        let placement: Option<&FilePlacement> = placements
            .iter()
            .find(|one| return one.target_folder == *only && !one.source.ends_with("/mod.rs"));
        let chosen: &FilePlacement = match placement {
            Some(chosen) => chosen,
            None => continue,
        };
        let to: String = format!("crate::{}::{{", folder_path_of_placement(chosen));
        if to == item.prefix {
            continue;
        }
        rewrites.push(PathRewrite {
            from: item.prefix,
            to,
            a_whole_path: None,
            a_list_of_every_target_folder: None,
        });
    }
    sort_longest_first(&mut rewrites);
    return Ok(rewrites);
}
