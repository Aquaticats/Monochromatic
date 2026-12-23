//! What:
//!  The folder graph a move writes its allow-list lines against,
//!  its loop walk and its line counts.
//! Why:
//!  Reconciliation needs the folders each file stands in after the move,
//!  the uses between them and the files that prove each use.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { postMoveFolderGraph, reachesBack, linkPathsNow, firstOfEach, reportAddedLines, countByFirstWord } from './native-source-folder-move-the-allow-list-graph.ts';
//! ```

/// Import sorted sets and maps for counts and uniqueness.
use std::collections::BTreeMap;
/// Import sorted sets for counts and uniqueness.
use std::collections::BTreeSet;
/// Import paths for link discovery.
use std::path::Path;
/// Import the ordered collections.
use crate::source_move_allow_collections::{
    OrderedStringMap,
    OrderedStringSet,
};
/// Import the graph and added-line records.
use crate::source_move_allow_model::{
    AddedAllowLine,
    AllowFilePlacement,
    PostMoveFolderGraph,
    PostMoveFolderGraphInput,
};
/// Import the text and path helpers.
use crate::source_move_allow_text::{
    compare_code_units,
    crate_chains_in,
    dirname,
    every_entry_under,
    first_of_each as keep_first_of_each,
    is_a_link,
    module_path_of_folder,
    production_text_of,
    without_level,
    without_the_src_prefix,
};

/// The folder one `crate::` path reaches,
/// and the prefix that names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderReachedBy({ segments, moduleFolders }) { for (let at = segments.length; at > 0; at -= 1) { const candidate = segments.slice(0, at).join('::'); const folder = moduleFolders.get(candidate); if (folder === undefined) continue; return { kind: 'aFolder', folder, resolved: candidate }; } return { kind: 'noFolder' }; }
/// ```
fn folder_reached_by(
    segments: &[String],
    module_folders: &OrderedStringMap<String>,
) -> Option<(String, String)> {
    let mut at: usize = segments.len();
    while at > 0 {
        let candidate: String = segments[..at].join("::");
        if let Some(folder) = module_folders.get(&candidate) {
            return Some((folder.clone(), candidate));
        }
        at -= 1;
    }
    return None;
}

/// The folders of the crate after the move,
/// each use between them and its proof.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function postMoveFolderGraph(input) { ... }
/// ```
pub fn post_move_folder_graph(
    input: &PostMoveFolderGraphInput,
) -> PostMoveFolderGraph {
    let mut placed: OrderedStringMap<String> = OrderedStringMap::new();
    for placement in &input.placements {
        placed.insert(
            format!("src/{}", placement.source),
            format!("src/{}", dirname(&placement.target)),
        );
    }
    let mut folder_of_file: OrderedStringMap<String> = OrderedStringMap::new();
    for (path, _text) in input.new_source_text.iter() {
        if input.unlinked.contains(path) {
            continue;
        }
        if let Some(here) = placed.get(path) {
            folder_of_file.insert(path.clone(), here.clone());
            continue;
        }
        let kept: String = dirname(path);
        let folder: String = if input.level_take {
            without_level(&kept, &input.source_root)
        } else {
            kept
        };
        folder_of_file.insert(path.clone(), folder);
    }
    let mut module_folders: OrderedStringMap<String> = OrderedStringMap::new();
    let mut seen_folders: OrderedStringSet = OrderedStringSet::new();
    for folder in folder_of_file.values() {
        if !seen_folders.insert(folder.clone()) {
            continue;
        }
        let segments: String = module_path_of_folder(
            &without_the_src_prefix(folder),
            &input.source_root,
        )
        .replace('/', "::");
        module_folders.insert(segments, folder.clone());
    }
    let mut edges: OrderedStringMap<OrderedStringSet> = OrderedStringMap::new();
    let mut user_of: OrderedStringMap<String> = OrderedStringMap::new();
    let mut moved_of: OrderedStringMap<String> = OrderedStringMap::new();
    let mut module_of_file: OrderedStringMap<String> = OrderedStringMap::new();
    for placement in &input.placements {
        let mut parts: Vec<String> = Vec::new();
        if !placement.module_path.is_empty() {
            parts.push(placement.module_path.clone());
        }
        if !placement.target_module.is_empty() {
            parts.push(placement.target_module.clone());
        }
        module_of_file.insert(
            parts.join("::"),
            format!("src/{}", placement.source),
        );
    }
    for (path, text) in input.new_source_text.iter() {
        let here: String = match folder_of_file.get(path) {
            Some(found) => found.clone(),
            None => continue,
        };
        let read: String = production_text_of(text, path);
        if read.is_empty() {
            continue;
        }
        for segments in crate_chains_in(&read) {
            let reaches: Option<(String, String)> =
                folder_reached_by(&segments, &module_folders);
            let (reaches_folder, resolved) = match reaches {
                Some(found) => found,
                None => continue,
            };
            if reaches_folder == here {
                continue;
            }
            match edges.get_mut(&here) {
                Some(held) => {
                    held.insert(reaches_folder.clone());
                }
                None => {
                    let mut held: OrderedStringSet = OrderedStringSet::new();
                    held.insert(reaches_folder.clone());
                    edges.insert(here.clone(), held);
                }
            }
            let key: String = format!("{here} -> {reaches_folder}");
            if !user_of.contains_key(&key) {
                user_of.insert(key.clone(), path.clone());
            }
            let resolved_count: usize = resolved.split("::").count();
            let below: String = if resolved_count < segments.len() {
                segments[resolved_count..].join("::")
            } else {
                String::new()
            };
            let moved: Option<String> = if below.is_empty() {
                None
            } else {
                module_of_file
                    .get(&format!("{resolved}::{below}"))
                    .cloned()
            };
            if let Some(moved_file) = moved
                && !moved_of.contains_key(&key)
            {
                moved_of.insert(key, moved_file);
            }
        }
    }
    return PostMoveFolderGraph {
        folder_of_file,
        edges,
        user_of,
        moved_of,
    };
}

/// Whether one folder reaches another,
/// making the use part of a loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reachesBack({ edges, from, to }) { const walk = [to]; const seen = new Set([to]); while (walk.length > 0) { const here = walk.pop(); for (const next of edges.get(here) ?? new Set()) { if (next === from) return true; if (seen.has(next)) continue; seen.add(next); walk.push(next); } } return false; }
/// ```
pub fn reaches_back(
    edges: &OrderedStringMap<OrderedStringSet>,
    from: &str,
    to: &str,
) -> bool {
    let mut walk: Vec<String> = Vec::new();
    walk.push(to.to_string());
    let mut seen: OrderedStringSet = OrderedStringSet::new();
    seen.insert(to.to_string());
    while let Some(here) = walk.pop() {
        if let Some(nexts) = edges.get(&here) {
            for next in nexts.iter() {
                if next.as_str() == from {
                    return true;
                }
                if seen.contains(next) {
                    continue;
                }
                seen.insert(next.clone());
                walk.push(next.clone());
            }
        }
    }
    return false;
}

/// Every `uses/` link the tree holds now,
/// each by its path under the crate root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function linkPathsNow({ crateRoot }) { const entries = await everyEntryUnder({ folder: join(crateRoot, 'src') }); const candidates = entries.filter((path) => path.split('/').includes('uses')); const aLink = await Promise.all(candidates.map((path) => isALink({ path: join(crateRoot, 'src', path) }))); return candidates.flatMap((path, at) => aLink[at] === true ? [`src/${path}`] : []); }
/// ```
pub fn link_paths_now(crate_root: &Path) -> Result<Vec<String>, std::io::Error> {
    let entries: Vec<String> =
        every_entry_under(&crate_root.join("src"), "")?;
    let mut results: Vec<String> = Vec::new();
    for path in entries {
        let in_uses: bool = path.split('/').any(|segment| return segment == "uses");
        if !in_uses {
            continue;
        }
        let full = crate_root.join("src").join(&path);
        if is_a_link(&full) {
            results.push(format!("src/{path}"));
        }
    }
    return Ok(results);
}

/// The values of one list,
/// each kept once,
/// in their original order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// firstOfEach({ values });
/// ```
pub fn first_of_each(values: &[String]) -> Vec<String> {
    return keep_first_of_each(values);
}

/// Every added line the list now holds that it did not hold before,
/// each once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reportAddedLines({ added, held, stood }) { const reported = []; const written = new Set(); for (const entry of added) { if (!held.has(entry.line) || stood.has(entry.line) || written.has(entry.line)) continue; written.add(entry.line); reported.push(entry); } return reported; }
/// ```
pub fn report_added_lines(
    added: &[AddedAllowLine],
    held: &OrderedStringSet,
    stood: &OrderedStringSet,
) -> Vec<AddedAllowLine> {
    let mut reported: Vec<AddedAllowLine> = Vec::new();
    let mut written: BTreeSet<String> = BTreeSet::new();
    for entry in added {
        if !held.contains(&entry.line)
            || stood.contains(&entry.line)
            || written.contains(&entry.line)
        {
            continue;
        }
        written.insert(entry.line.clone());
        reported.push(entry.clone());
    }
    return reported;
}

/// The count of each first word in one list,
/// keys in code-unit order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function countByFirstWord({ lines }) { const counts = {}; for (const line of lines) { const word = wordOf({ words: line.split(' '), position: 0 }); counts[word] = (counts[word] ?? 0) + 1; } const words = Object.keys(counts).toSorted(); return Object.fromEntries(words.map((word) => [word, counts[word]])); }
/// ```
pub fn count_by_first_word(lines: &[String]) -> OrderedStringMap<usize> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for line in lines {
        let word: String = match line.split(' ').next() {
            Some(found) => found.to_string(),
            None => String::new(),
        };
        match counts.get_mut(&word) {
            Some(count) => {
                *count += 1;
            }
            None => {
                counts.insert(word, 1);
            }
        }
    }
    let mut words: Vec<String> = counts.keys().cloned().collect();
    words.sort_by(|left, right| return compare_code_units(left, right));
    let mut ordered: OrderedStringMap<usize> = OrderedStringMap::new();
    for word in words {
        let count: usize = match counts.get(&word) {
            Some(found) => *found,
            None => 0,
        };
        ordered.insert(word, count);
    }
    return ordered;
}

/// Re-export the placement reader's type for callers inspecting graph inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FilePlacement = AllowFilePlacement;
/// ```
pub fn graph_placement_target(placement: &AllowFilePlacement) -> String {
    return placement.target.clone();
}
