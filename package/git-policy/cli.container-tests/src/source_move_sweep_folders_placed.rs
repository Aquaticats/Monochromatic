//! What:
//!  The folders the placement data and group record place,
//!  and whether one folder's files already stand at their targets.
//! Why:
//!  A sweep must list every target folder so a standing target is not hidden,
//!  and a second sweep meets a moved folder as already at its target.
//!  Captured from `native-move-every-source-folder-the-folders-the-data-places.ts`.

/// Import the placement records already in this crate.
use crate::source_placement::{
    PlacementAnswer,
    PlacementData,
    PlacementRow,
};
/// Import the group record shape.
use crate::source_placement_group_record::TheGroupOfEachTargetFolder;
/// Import the group record reader and refusal.
use crate::source_placement_reading_the_group_record::read_group_record;
/// Import the placed-folder path helpers.
use crate::source_placement_the_path_a_placed_file_takes::{
    target_folder_path,
    under_source_root,
};
/// Import the boundary failure type.
use crate::source_move_sweep_failure::SweepFailure;
/// Import the path existence probe.
use crate::source_move_sweep_paths::stands_at;
/// Import sorted collections for deterministic output.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Import paths for injected crate roots.
use std::path::{
    Path,
    PathBuf,
};

/// Read the group file's record,
/// answering none when no file stands there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function groupRecordOrNothing({ path }): Promise<{ kind: 'read'; group } | { kind: 'none' }>
/// ```
pub fn group_record_or_nothing(
    path: &Path
) -> Result<Option<TheGroupOfEachTargetFolder>, SweepFailure> {
    // Whether an entry stands at the path, where a permission fault propagates.
    let present: bool = match std::fs::metadata(path) {
        Ok(_metadata) => true,
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                false
            } else {
                return Err(SweepFailure::Other(error.to_string()));
            }
        }
    };
    if !present {
        return Ok(None);
    }
    return match read_group_record(path) {
        Ok(group) => Ok(Some(group)),
        Err(error) => Err(SweepFailure::from(error)),
    };
}

/// Whether every file the data places for one folder already stands at its target,
/// or every source is gone and the folder has nothing left to place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function alreadyAtItsTarget({ crateRoot, answer }): Promise<boolean>
/// ```
pub fn already_at_its_target(
    crate_root: &Path,
    answer: &PlacementAnswer,
) -> Result<bool, std::io::Error> {
    // The files the data places for this folder.
    let placed = &answer.placements;
    if placed.is_empty() {
        return Ok(answer.refused.is_empty()
            && answer.split_indexes.is_empty()
            && answer.removed_indexes.is_empty());
    }
    if !answer.refused.is_empty() {
        return Ok(false);
    }
    // The source root folder the placement paths are read under.
    let source_root: PathBuf = crate_root.join("src");
    for placement in placed {
        if placement.source == placement.target {
            continue;
        }
        // Whether the source file still stands where the data read it.
        let source_stands: bool = stands_at(&source_root.join(&placement.source))?;
        if source_stands {
            return Ok(false);
        }
        // Whether the target file already stands where the move sent it.
        let target_stands: bool = stands_at(&source_root.join(&placement.target))?;
        if !target_stands {
            return Ok(false);
        }
    }
    return Ok(true);
}

/// Every folder a move may put a file in,
/// as paths under `src/`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namedFolders({ data, group, sourceRoot, decided }): readonly string[]
/// ```
pub fn named_folders(
    data: &PlacementData,
    group: Option<&TheGroupOfEachTargetFolder>,
    source_root: &str,
    decided: Option<&BTreeMap<String, PlacementRow>>,
) -> Vec<String> {
    // The empty group record used when the tree holds no group file.
    let empty_group: TheGroupOfEachTargetFolder =
        TheGroupOfEachTargetFolder::default();
    // The group record, or the empty one.
    let the_group: &TheGroupOfEachTargetFolder = match group {
        Some(found) => found,
        None => &empty_group,
    };
    // Each `crate/folder` the data or the decided rows name.
    let mut targets: BTreeSet<String> = BTreeSet::new();
    for row in data.placements.values() {
        if !row.folder.is_empty() {
            let _inserted = targets.insert(format!("{}/{}", row.crate_name, row.folder));
        }
    }
    for list in data.folder_placement.values() {
        for target in list {
            let _inserted = targets.insert(target.target.clone());
        }
    }
    if let Some(rows) = decided {
        for row in rows.values() {
            if !row.folder.is_empty() {
                let _inserted =
                    targets.insert(format!("{}/{}", row.crate_name, row.folder));
            }
        }
    }
    // The paths those targets stand at, plus shelves and lifted libraries.
    let mut folders: BTreeSet<String> = BTreeSet::new();
    for key in &targets {
        // The crate's own name's slash and its folder prefix.
        let slash: Option<usize> = key.find('/');
        let slash_at: usize = match slash {
            Some(index) if index > 0 => index,
            _other => continue,
        };
        // The crate name and target folder the key spells.
        let crate_name: &str = &key[..slash_at];
        let folder: &str = &key[slash_at + 1..];
        // The target folder's path, shelf and missing piece.
        let path = target_folder_path(the_group, crate_name, folder, source_root);
        let chosen: String = match path.missing {
            None => path.path,
            Some(_missing) => under_source_root(source_root, folder),
        };
        let _inserted = folders.insert(chosen);
    }
    for (name, shelf) in &the_group.shelves {
        if shelf.kind == crate::source_placement_group_record::ShelfKind::Group {
            let _inserted = folders.insert(under_source_root(source_root, name));
        }
    }
    for library in the_group.libraries.values() {
        if library.stands == "lifted" {
            let _inserted = folders
                .insert(under_source_root(source_root, &library.spelled_as));
        }
    }
    return folders.into_iter().collect();
}

/// The folders the data's own rows place files in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rowFoldersOf({ data, sourceRoot }): readonly string[]
/// ```
pub fn row_folders_of(
    data: &PlacementData,
    source_root: &str,
) -> Vec<String> {
    // Each row's folder as a path under `src/`.
    let mut folders: BTreeSet<String> = BTreeSet::new();
    for row in data.placements.values() {
        let _inserted = folders.insert(format!("{source_root}/{}", row.folder));
    }
    return folders.into_iter().collect();
}

/// The folders a move puts files in,
/// from the data's folder targets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function targetFoldersOf({ data, sourceRoot }): readonly string[]
/// ```
pub fn target_folders_of(
    data: &PlacementData,
    source_root: &str,
) -> Vec<String> {
    // Each target folder as a path under `src/`.
    let mut targets: BTreeSet<String> = BTreeSet::new();
    for list in data.folder_placement.values() {
        for target in list {
            // Where the crate name ends in the target key.
            let slash: Option<usize> = target.target.find('/');
            if let Some(index) = slash
                && index > 0
            {
                let _inserted = targets
                    .insert(format!("{source_root}/{}", &target.target[index + 1..]));
            }
        }
    }
    return targets.into_iter().collect();
}
