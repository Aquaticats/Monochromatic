//! What:
//!  The path pairs a move rewrites,
//!  worked out from the placements,
//!  the old folder and the source root,
//!  and the carried folders folded from those pairs.
//! Why:
//!  Every later rewrite step reads one longest-first pair list and one carried-folder list,
//!  so both are computed once here from typed inputs.
//!  Captured from `native-source-folder-move-the-path-rewrites-of-a-move.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { rewritePaths, carriedFoldersOf } from './native-source-folder-move-the-path-rewrites-of-a-move.ts';
//! ```

/// Import the longest-first rewrite sort.
use crate::source_move_path_lexing::sort_longest_first;
/// Import the path helpers the rewrites use.
use crate::source_move_path_paths::{
    dirname,
    last_segment,
};
/// Import the path rewrite and carried folder records.
use crate::source_move_path_types::{
    CarriedFolder,
    PathRewrite,
};
/// Import the shared placement record.
use crate::source_placement::FilePlacement;
/// Import UTF-16 ordering for JavaScript's default sort.
use monochromatic_javascript_text::javascript_order as compare_utf16;

/// The inputs one move's path pairs are worked out from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RewritePathsInput = { placements: FilePlacement[]; oldFolder: string; sourceFolder: string; sourceRoot: string; levelTake: boolean; theFolderGoes: boolean };
/// ```
pub struct RewritePathsInput<'a> {
    /// Every placed file,
    /// with the rule that placed it.
    pub placements: &'a [FilePlacement],
    /// The old folder's own name.
    pub old_folder: &'a str,
    /// The source folder's path under `src/`.
    pub source_folder: &'a str,
    /// The crate's source root under `src/`.
    pub source_root: &'a str,
    /// Whether this move also takes the source root's own level.
    pub level_take: bool,
    /// Whether the folder leaves the crate root for a shelf.
    pub the_folder_goes: bool,
}

/// What:
///  `pair` builds one path rewrite from its old and new path,
///  with both optional whole-path flags absent.
/// Why:
///  every rewrite the planner answers starts without the flags a later step sets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { from, to };
/// ```
fn pair(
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
///  `push_unique` appends one target folder to a list when the list does not hold it yet.
/// Why:
///  a folder named twice by a rewrite is listed once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!folders.includes(folder)) folders.push(folder);
/// ```
fn push_unique(
    targets: &mut Vec<String>,
    target: &str,
) {
    if !targets.iter().any(|one| return one == target) {
        targets.push(target.to_string());
    }
}

/// The source paths a moved file's old path stands under,
/// longest old path first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rewritePaths({ placements, oldFolder, sourceFolder, sourceRoot, levelTake, theFolderGoes });
/// ```
pub fn rewrite_paths(input: &RewritePathsInput<'_>) -> Vec<PathRewrite> {
    let mut paths: Vec<PathRewrite> = Vec::new();
    for placement in input.placements {
        let old_file: String = last_segment(&placement.source);
        let new_file: String = last_segment(&placement.target);
        let old_directory: String = dirname(&placement.source);
        let new_directory: String = dirname(&placement.target);
        for prefix in ["src/", ""] {
            paths.push(pair(
                format!("{prefix}{old_directory}/{old_file}"),
                format!("{prefix}{new_directory}/{new_file}"),
            ));
        }
        if old_file != new_file {
            paths.push(pair(
                format!("#[path = \"{old_file}\"]"),
                format!("#[path = \"{new_file}\"]"),
            ));
        }
    }
    // Each source folder's target folders, in the order placements name them.
    let mut homes: Vec<(String, Vec<String>)> = Vec::new();
    for placement in input.placements {
        let from: String = dirname(&placement.source);
        let to: String = dirname(&placement.target);
        match homes
            .iter_mut()
            .find(|(folder, _targets)| return *folder == from)
        {
            Some((_folder, targets)) => push_unique(targets, &to),
            None => {
                let targets: Vec<String> = vec![to];
                homes.push((from, targets));
            }
        }
    }
    if input.the_folder_goes {
        for (folder, targets) in &homes {
            if targets.iter().any(|target| return target == ".") {
                continue;
            }
            let mut sorted: Vec<String> = targets.clone();
            sorted.sort_by(|left, right| return compare_utf16(left, right));
            let written: Vec<String> = sorted
                .iter()
                .map(|target| return format!("src/{target}/"))
                .collect();
            paths.push(PathRewrite {
                from: format!("src/{folder}/"),
                to: written.join(", "),
                a_whole_path: Some(true),
                a_list_of_every_target_folder: Some(true),
            });
        }
        let own: Option<&Vec<String>> = homes
            .iter()
            .find(|(folder, _targets)| return folder == input.source_folder)
            .map(|(_folder, targets)| return targets);
        let only: Option<&String> = own
            .filter(|targets| {
                return targets.len() == 1 && !targets.iter().any(|one| return one == ".");
            })
            .map(|targets| return &targets[0]);
        if let Some(target) = only {
            let prefix: String = format!("{}/", input.source_root);
            let bare: String = if !input.source_root.is_empty() && target.starts_with(&prefix) {
                target[prefix.len()..].to_string()
            } else {
                target.clone()
            };
            paths.push(PathRewrite {
                from: format!("{}/", input.old_folder),
                to: format!("{bare}/"),
                a_whole_path: Some(true),
                a_list_of_every_target_folder: None,
            });
        }
    }
    if input.level_take {
        paths.push(pair(
            format!("src/{}", input.source_root),
            "src".to_string(),
        ));
    }
    sort_longest_first(&mut paths);
    return paths;
}

/// What:
///  `without_one_trailing_slash` drops one trailing slash from a path.
///  Its sibling `trim_one_slash` in the folder-twice check does the same for spelling counts.
/// Why:
///  folder folding reads a folder and its slashed spelling as one end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.endsWith('/') ? path.slice(0, -1) : path;
/// ```
fn without_one_trailing_slash(path: &str) -> &str {
    return path.strip_suffix('/').unwrap_or(path);
}

/// Every folder one move carries away,
/// read from the whole-path rewrites it makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// carriedFoldersOf({ paths });
/// ```
pub fn carried_folders_of(paths: &[PathRewrite]) -> Vec<CarriedFolder> {
    let mut names: Vec<String> = Vec::new();
    // Each carried folder's own path under `src/`, by its own name.
    let mut under_src: Vec<(String, String)> = Vec::new();
    // Each folder's target folders after the move, in first-seen order.
    let mut after: Vec<(String, Vec<String>)> = Vec::new();
    for path in paths {
        if path.a_whole_path != Some(true) {
            continue;
        }
        let folder: &str = without_one_trailing_slash(&path.from);
        let name: String = last_segment(folder);
        if name.is_empty() {
            continue;
        }
        if !names.iter().any(|one| return one == &name) {
            names.push(name.clone());
        }
        if path.from.starts_with("src/") {
            let value: String = folder.get("src/".len()..).unwrap_or("").to_string();
            match under_src
                .iter_mut()
                .find(|(key, _value)| return key == &name)
            {
                Some((_key, held)) => *held = value,
                None => under_src.push((name.clone(), value)),
            }
        }
        let targets: &mut Vec<String> =
            match after.iter_mut().find(|(key, _value)| return key == &name) {
                Some((_key, held)) => held,
                None => {
                    after.push((name.clone(), Vec::new()));
                    &mut after.last_mut().expect("just pushed").1
                }
            };
        for target in path.to.split(", ") {
            let under: &str = without_one_trailing_slash(target);
            let spelled: String = if under.starts_with("src/") {
                format!("{under}/")
            } else {
                format!("src/{under}/")
            };
            push_unique(targets, &spelled);
        }
    }
    let old_paths: Vec<String> = paths
        .iter()
        .map(|path| return without_one_trailing_slash(&path.from).to_string())
        .collect();
    return names
        .iter()
        .map(|name| {
            let path_under_src: String = under_src
                .iter()
                .find(|(key, _value)| return key == name)
                .map(|(_key, value)| return value.clone())
                .unwrap_or_else(|| return name.clone());
            let to: Vec<String> = after
                .iter()
                .find(|(key, _value)| return key == name)
                .map(|(_key, values)| return values.clone())
                .unwrap_or_default();
            let slash_name: String = format!("{name}/");
            let nested_slash_name: String = format!("/{name}/");
            let under: Vec<String> = old_paths
                .iter()
                .filter(|path| {
                    return (*path == name)
                        || path.starts_with(&slash_name)
                        || path.contains(&nested_slash_name);
                })
                .cloned()
                .collect();
            return CarriedFolder {
                from: name.clone(),
                path_under_src,
                to,
                under,
            };
        })
        .collect();
}
