//! What:
//!  The collisions and retired-index checks a move refuses before its first write.
//! Why:
//!  Two files at one target name,
//!  a target already holding an entry,
//!  or a retired index whose child folder still stands would lose work.
//!  Captured from `native-source-folder-move-refusing-a-taken-target.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { refuseCollisions, aRetiredIndexWhoseChildStillStands } from './native-source-folder-move-refusing-a-taken-target.ts';
//! ```

/// Import sorted sets for placed sources.
use std::collections::BTreeSet;

/// Import path types for the injected crate root.
use std::path::Path;
use std::path::PathBuf;

/// Import the shared file walk.
use crate::source_placement_reading_the_source_tree::source_tree_files;
/// Import path helpers and path-kind reading.
use crate::source_move_visibility_source_paths::PathKind;
use crate::source_move_visibility_source_paths::path_kind_of;
use crate::source_move_visibility_source_paths::relative_path;
/// Import records and the refusal type.
use crate::source_move_visibility_types::RetiredIndexReference;
use crate::source_move_visibility_types::SourceMoveVisibilityError;
use crate::source_move_visibility_types::VisibilityPlacement;

/// Refuse the two collisions a dry run must show as well as a real one does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function refuseCollisions({ crateRoot, answer }): Promise<void>
/// ```
pub fn refuse_collisions(
    crate_root: &Path,
    placements: &[VisibilityPlacement],
) -> Result<(), SourceMoveVisibilityError> {
    // The source files that would end at one target name,
    // in first-target order.
    let mut at_one_target: Vec<(String, Vec<String>)> = Vec::new();
    for placement in placements {
        let mut found: Option<&mut Vec<String>> = None;
        for (target, sources) in &mut at_one_target {
            if *target == placement.target {
                found = Some(sources);
                break;
            }
        }
        match found {
            Some(sources) => sources.push(placement.source.clone()),
            None => at_one_target.push((
                placement.target.clone(),
                vec![placement.source.clone()],
            )),
        }
    }
    for (target, sources) in &at_one_target {
        if sources.len() <= 1 {
            continue;
        }
        // Whether every colliding source is a folder index,
        // which merge into one target index.
        let all_indexes: bool = sources
            .iter()
            .all(|source| return source.ends_with("/mod.rs"));
        if all_indexes {
            continue;
        }
        return Err(SourceMoveVisibilityError::refusal(format!(
            "'{}' would both end at '{target}': the data places two source files at one target name",
            sources.join("' and '")
        )));
    }
    for placement in placements {
        if placement.source == placement.target {
            continue;
        }
        if placement.source.ends_with("/mod.rs") && placement.target.ends_with("/mod.rs") {
            continue;
        }
        // The path the target holds under the crate's `src/`.
        let target_path: PathBuf = crate_root.join("src").join(&placement.target);
        let kind: PathKind = path_kind_of(&target_path)?;
        if kind != PathKind::Missing {
            return Err(SourceMoveVisibilityError::refusal(format!(
                "'{}' already holds a file: the target of '{}' is not empty",
                placement.target, placement.source
            )));
        }
    }
    return Ok(());
}

/// One retired index and one child folder it declares.
struct DeclaredChild<'a> {
    /// The retired index that names the child.
    retired: &'a RetiredIndexReference,
    /// The child folder's own name.
    child: &'a String,
}

/// Every file one folder holds,
/// and nothing when the folder stands nowhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function filesOfTheFolder({ folderPath, folder, retired }): Promise<string[]>
/// ```
fn files_of_the_folder(
    folder_path: &Path,
    folder: &str,
    retired: &RetiredIndexReference,
) -> Result<Vec<PathBuf>, SourceMoveVisibilityError> {
    return match source_tree_files(folder_path) {
        Ok(found) => Ok(found),
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                return Ok(Vec::new());
            }
            // Every child folder the retired index declares.
            let children: String = retired.children.join(", ");
            return Err(SourceMoveVisibilityError::refusal(format!(
                "the move cannot read 'src/{folder}', where the index '{}' declares the child folder '{children}': {error}, and a folder it cannot read may still hold the module that line declares, so nothing of this move is written",
                retired.source
            )));
        }
    };
}

/// The refusal for one declared child folder that still holds an unplaced Rust file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function aChildThatStillStands({ crateRoot, one, placed }): Promise<string>
/// ```
fn a_child_that_still_stands(
    crate_root: &Path,
    declared: DeclaredChild<'_>,
    placed: &BTreeSet<String>,
) -> Result<String, SourceMoveVisibilityError> {
    // The child folder's path under `src/`.
    let folder: String = format!("{}/{}", declared.retired.folder, declared.child);
    // The folder's own path under the crate's root.
    let folder_path: PathBuf = crate_root.join("src").join(&folder);
    // Every file of the folder.
    let standing: Vec<PathBuf> = files_of_the_folder(&folder_path, &folder, declared.retired)?;
    // The first Rust file of the folder this move does not place.
    let mut first: Option<String> = None;
    for path in standing {
        // The file's path relative to the folder.
        let relative: String = relative_path(&folder_path, &path);
        // The file's path under `src/`.
        let under_src: String = format!("{folder}/{relative}");
        if under_src.ends_with(".rs") && !placed.contains(&under_src) {
            first = Some(under_src);
            break;
        }
    }
    let Some(first_file) = first else {
        return Ok(String::new());
    };
    return Ok(format!(
        "the index '{}' declares the child folder '{}', whose file 'src/{first_file}' stays\n beside this move: the move would retire the index of a folder whose child never left, so nothing of this move is written",
        declared.retired.source, declared.child
    ));
}

/// The first sentence refusing a retired index whose declared child still stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function aRetiredIndexWhoseChildStillStands({ crateRoot, answer }): Promise<string>
/// ```
pub fn a_retired_index_whose_child_still_stands(
    crate_root: &Path,
    placements: &[VisibilityPlacement],
    retired_indexes: &[RetiredIndexReference],
) -> Result<String, SourceMoveVisibilityError> {
    // Every file this move places.
    let mut placed: BTreeSet<String> = BTreeSet::new();
    for placement in placements {
        placed.insert(placement.source.clone());
    }
    // Each declared child folder with its retired index.
    let mut declared: Vec<DeclaredChild<'_>> = Vec::new();
    for retired in retired_indexes {
        for child in &retired.children {
            declared.push(DeclaredChild {
                retired,
                child,
            });
        }
    }
    // Every sentence read before the first refusal is chosen.
    let mut sentences: Vec<String> = Vec::new();
    for one in declared {
        sentences.push(a_child_that_still_stands(crate_root, one, &placed)?);
    }
    for sentence in sentences {
        if !sentence.is_empty() {
            return Ok(sentence);
        }
    }
    return Ok(String::new());
}
