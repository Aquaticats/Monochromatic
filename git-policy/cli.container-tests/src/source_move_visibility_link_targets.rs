//! What:
//!  The links a move already aimed,
//!  the taken link names it refuses,
//!  and the symlink tests they share.
//! Why:
//!  A standing link that already points where a move would write it is kept,
//!  while a link name another entry holds is refused before the first write.
//!  Captured from `native-source-folder-move-refusing-a-taken-target-the-link-targets.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { linksAlreadyAimed, refuseTakenLinkNames, isALink } from './native-source-folder-move-refusing-a-taken-target-the-link-targets.ts';
//! ```

/// Import sorted maps and sets for link plans.
use std::collections::BTreeMap;
/// What:
///  `BTreeSet` is a sorted set of link paths already aimed at a target.
///  Its sibling `HashSet` would give those paths no stable order.
/// Why:
///  the check keeps each already-aimed much link path once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aimed = new Set<string>();
/// ```
use std::collections::BTreeSet;

/// Import path types for link resolution.
use std::path::Path;
/// What:
///  `PathBuf` is an owned growable filesystem path.
///  Its sibling `Path` is borrowed and could not be stored in the record that holds each link.
/// Why:
///  the link names and their resolved targets are kept as owned paths for the whole check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const target = resolve(crateRoot, path);
/// ```
use std::path::PathBuf;

/// Import path normalization and link-target arithmetic.
use crate::source_move_visibility_source_paths::link_target_after_the_move;
/// What:
///  `normalize_path` is one absolute path with its `.` and `..` segments resolved lexically.
///  Its sibling `resolve_path` resolves a path against a base folder first.
/// Why:
///  two link paths are compared only after both are normalized.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// normalizePath({ path });
/// ```
use crate::source_move_visibility_source_paths::normalize_path;
/// What:
///  `resolve_path` resolves one path against a base folder and normalizes it lexically.
///  Its sibling `normalize_path` normalizes an absolute path without a base.
/// Why:
///  each link's new name and target are resolved from the crate root before they are compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolvePath({ base, path });
/// ```
use crate::source_move_visibility_source_paths::resolve_path;
/// Import the moved-path and refusal records.
use crate::source_move_visibility_types::MovedPath;
/// What:
///  `SourceMoveVisibilityError` is a refusal carrying the TypeScript error class name and sentence.
///  Its sibling a plain `String` would lose the class name the fixtures compare.
/// Why:
///  a link name another file already holds is refused with that error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new SourceFolderMoveRefusalError(message);
/// ```
use crate::source_move_visibility_types::SourceMoveVisibilityError;

/// Whether one path is a symbolic link,
/// never following it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function isALink({ path }): Promise<boolean>
/// ```
pub fn is_a_link(path: &Path) -> bool {
    return std::fs::read_link(path).is_ok();
}

/// Whether one path holds an entry of any kind,
/// a link whose target is gone included.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function entryExists({ path }): Promise<boolean>
/// ```
fn entry_exists(path: &Path) -> bool {
    return std::fs::symlink_metadata(path).is_ok();
}

/// Whether one link the move would write already stands,
/// aimed where the move would point it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function isAlreadyAimed({ crateRoot, link, sourceFolder, sourceRoot, levelTake, folderPaths }): Promise<boolean>
/// ```
fn is_already_aimed(
    crate_root: &Path,
    link: &MovedPath,
    source_folder: &str,
    source_root: &str,
    level_take: bool,
    folder_paths: &BTreeMap<String, String>,
) -> Result<bool, std::io::Error> {
    // The link's own path and the path the move writes it at.
    let from: PathBuf = crate_root.join(&link.from);
    let to: PathBuf = crate_root.join(&link.to);
    if from == to {
        return Ok(false);
    }
    if !is_a_link(&from) {
        return Ok(false);
    }
    if !is_a_link(&to) {
        return Ok(false);
    }
    // The target the standing link spells.
    let from_target = std::fs::read_link(&from)?;
    // The folder the standing link stands in.
    let from_base: &Path = match from.parent() {
        Some(found) => found,
        None => Path::new("/"),
    };
    // The target the standing link resolves to.
    let old_target: PathBuf = resolve_path(from_base, &from_target);
    // The target the move would write at the standing link's own name.
    let new_target: String = link_target_after_the_move(
        &old_target,
        &to,
        crate_root,
        source_folder,
        source_root,
        level_take,
        folder_paths,
    );
    // The target the standing new link spells.
    let to_target = std::fs::read_link(&to)?;
    // The folder the new link stands in.
    let to_base: &Path = match to.parent() {
        Some(found) => found,
        None => Path::new("/"),
    };
    // Both resolved targets compared without lexical differences.
    let standing_target: PathBuf = resolve_path(to_base, &to_target);
    let wanted_target: PathBuf = normalize_path(&to_base.join(&new_target));
    return Ok(standing_target == wanted_target);
}

/// Every link a move would write whose name already holds a link pointing where it would point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function linksAlreadyAimed({ crateRoot, links, sourceFolder, sourceRoot, levelTake, folderPaths }): Promise<Set<string>>
/// ```
pub fn links_already_aimed(
    crate_root: &Path,
    links: &[MovedPath],
    source_folder: &str,
    source_root: &str,
    level_take: bool,
    folder_paths: &BTreeMap<String, String>,
) -> Result<BTreeSet<String>, std::io::Error> {
    // The old path of each link the move finds already aimed.
    let mut kept: BTreeSet<String> = BTreeSet::new();
    for link in links {
        if is_already_aimed(
            crate_root,
            link,
            source_folder,
            source_root,
            level_take,
            folder_paths,
        )? {
            kept.insert(link.from.clone());
        }
    }
    return Ok(kept);
}

/// Refuse a move whose link would be written at a name another entry already holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function refuseTakenLinkNames({ crateRoot, moved }): Promise<void>
/// ```
pub fn refuse_taken_link_names(
    crate_root: &Path,
    moved: &[MovedPath],
) -> Result<(), SourceMoveVisibilityError> {
    // Every path this move frees.
    let mut freed: BTreeSet<String> = BTreeSet::new();
    for path in moved {
        freed.insert(path.from.clone());
    }
    // The names this move's own links write.
    let mut taken: BTreeSet<String> = BTreeSet::new();
    // Whether each old path stands as a link.
    let mut a_link: Vec<bool> = Vec::new();
    // Whether each new path already holds an entry.
    let mut holds_an_entry: Vec<bool> = Vec::new();
    for path in moved {
        // The path the move renames.
        let from_path: PathBuf = crate_root.join(&path.from);
        // The path the move writes.
        let to_path: PathBuf = crate_root.join(&path.to);
        a_link.push(is_a_link(&from_path));
        holds_an_entry.push(entry_exists(&to_path));
    }
    for (at, path) in moved.iter().enumerate() {
        if path.to == path.from {
            continue;
        }
        if !a_link[at] {
            continue;
        }
        if taken.contains(&path.to) {
            return Err(SourceMoveVisibilityError::refusal(format!(
                "two links of this move would be written at '{}': the move refuses before its first write rather than lose one of them",
                path.to
            )));
        }
        taken.insert(path.to.clone());
        if freed.contains(&path.to) {
            continue;
        }
        if !holds_an_entry[at] {
            continue;
        }
        return Err(SourceMoveVisibilityError::refusal(format!(
            "'{}' already holds a link or a file, and the move would write the link of '{}' there: the move refuses before its first write rather than replace what stands",
            path.to, path.from
        )));
    }
    return Ok(());
}
