//! What:
//!  The paths one source-folder move writes,
//!  worked out before anything changes.
//! Why:
//!  Placements,
//!  path rewrites,
//!  carried folders,
//!  target folder maps and the leave-standing split are read from one plan the mover,
//!  the apply step and the report share.
//!  Captured from `package/git-policy/cli/bin/native-source-folder-move-the-paths-a-move-writes.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { thePathsOfAMove } from './native-source-folder-move-the-paths-a-move-writes.ts';
//! ```

/// Import serialization support for the plan record.
use serde::Serialize;
/// Import placement records the plan embeds.
use crate::source_placement::FilePlacement;
use crate::source_placement::PlacementAnswer;
use crate::source_placement::PlacementData;
use crate::source_placement::SplitIndexPlacement;
/// Import the boundary traits and layout facts.
use crate::source_move_model_boundaries::DeclaredPairsInput;
use crate::source_move_model_boundaries::ReexportsInput;
use crate::source_move_model_boundaries::RewritePathsInput;
use crate::source_move_model_boundaries::SourceLayoutFacts;
use crate::source_move_model_boundaries::TheMovePathBoundaries;
/// Import the folder-map and nested-folder rewrite builders.
use crate::source_move_model_folder_paths_of_a_move::FolderMapsInput;
use crate::source_move_model_folder_paths_of_a_move::NestedFolderRewritesInput;
use crate::source_move_model_folder_paths_of_a_move::TheFolderMaps;
use crate::source_move_model_folder_paths_of_a_move::nested_folder_rewrites_of;
use crate::source_move_model_folder_paths_of_a_move::the_folder_maps_of;
/// Import the files-kept reader and its sentinel.
use crate::source_move_model_files_a_folder_keeps::TheFilesKept;
use crate::source_move_model_files_a_folder_keeps::TheFilesLeaving;
use crate::source_move_model_files_a_folder_keeps::the_files_a_folder_keeps;
/// Import the path helpers.
use crate::source_move_model_path_of_each_move::last_segment;
use crate::source_move_model_path_of_each_move::without_level;
/// Import the shared options,
/// move-path and rewrite records.
use crate::source_move_model_records::CarriedFolder;
use crate::source_move_model_records::MoveOptions;
use crate::source_move_model_records::MovedPath;
use crate::source_move_model_records::PathRewrite;
use crate::source_move_model_records::TargetBlock;
/// Import the group record.
use crate::source_placement_group_record::TheGroupOfEachTargetFolder;
/// Import sorted maps and sets for the plan.
use std::collections::BTreeMap;
use std::collections::BTreeSet;

/// What:
///  What a move was handed to plan its paths.
/// Why:
///  The options,
///  placement answer,
///  target blocks,
///  layout,
///  group record,
///  planning data,
///  level take and leaving files all cross this boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlanMoveOptions = { options; answer; blocks; layout; group; data; levelTake; leaving? };
/// ```
pub struct PlanMoveOptions<'a> {
    /// The move's own words.
    pub options: &'a MoveOptions,
    /// Every file with the rule that placed it,
    /// and every split answer.
    pub answer: &'a PlacementAnswer,
    /// Each target folder's block,
    /// keyed by the folder's name.
    pub blocks: &'a BTreeMap<String, TargetBlock>,
    /// The crate's source root and program crate.
    pub layout: &'a dyn SourceLayoutFacts,
    /// The shelf each target folder stands under.
    pub group: &'a TheGroupOfEachTargetFolder,
    /// The planning data.
    pub data: &'a PlacementData,
    /// Whether this move also takes the source root's own level.
    pub level_take: bool,
    /// The files a file move leaves in the folder,
    /// when it supplies them.
    pub leaving: Option<&'a TheFilesLeaving>,
}

/// What:
///  Every path a move writes,
///  worked out before the mover reads or writes a file.
/// Why:
///  The apply step and the report read one complete path plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheMovePaths = { sourceRoot; levelTake; group; oldFolder; leavingFiles?; theFolderGoes; placements; placementMoved; paths; reexports; splitIndexes; removed; carried; childFolders; declaredPairs; folderPaths; modulePaths; folderOf; newPathOf };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TheMovePaths {
    /// The crate's source root under `src/`.
    pub source_root: String,
    /// Whether this move takes the source root's own level.
    pub level_take: bool,
    /// The group record whose shelves the crate root's declarations read.
    #[serde(serialize_with = "crate::source_move_model_group_wire::serialize_group")]
    pub group: TheGroupOfEachTargetFolder,
    /// The old folder's own name,
    /// the last segment of its path under `src/`.
    pub old_folder: String,
    /// The files this move leaves in the folder,
    /// when the whole folder stays.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub leaving_files: Option<TheFilesLeaving>,
    /// Whether this move carries the whole folder away.
    pub the_folder_goes: bool,
    /// Every placed file,
    /// with the source root's level off its target when it goes.
    pub placements: Vec<FilePlacement>,
    /// The paths this move renames,
    /// one for each placed file it carries.
    pub placement_moved: Vec<MovedPath>,
    /// The path pairs every line naming a moved file or folder is rewritten by.
    pub paths: Vec<PathRewrite>,
    /// The rewrites a line naming an old index's re-export needs.
    pub reexports: Vec<PathRewrite>,
    /// Each index the folder's own index was split into.
    pub split_indexes: Vec<SplitIndexPlacement>,
    /// Every path this move removes.
    pub removed: Vec<String>,
    /// Every folder this move carries away.
    pub carried: Vec<CarriedFolder>,
    /// The source folders standing inside the moved folder.
    pub child_folders: BTreeSet<String>,
    /// The folder-and-module pairs a moved file's `#[path]` line declares.
    pub declared_pairs: Vec<PathRewrite>,
    /// The path each target folder has after the move.
    pub folder_paths: BTreeMap<String, String>,
    /// The segments each target folder is named by after the move.
    pub module_paths: BTreeMap<String, String>,
    /// The target folder of each placed file,
    /// keyed by its crate-root path.
    pub folder_of: BTreeMap<String, String>,
    /// The old path of each moved file mapped to its new path.
    pub new_path_of: BTreeMap<String, String>,
}

/// What:
///  Works out every path a move writes from the placement data and the tree.
/// Why:
///  The move must know every rename,
///  rewrite,
///  removal and carried folder
///  before its first write so a refusal changes nothing on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thePathsOfAMove(input: PlanMoveOptions): Promise<TheMovePaths>
/// ```
pub fn the_paths_of_a_move(
    input: &PlanMoveOptions<'_>,
    boundaries: &dyn TheMovePathBoundaries,
) -> Result<TheMovePaths, crate::source_move_model_error::SourceMoveError> {
    // The move's own crate root and source folder.
    let source_folder: &str = input.options.source_folder.as_str();
    // The crate's source root under `src/`.
    let source_root: &str = input.layout.source_folder();
    // The old folder's own name, the last segment of its path.
    let old_folder: String = last_segment(source_folder);
    // The files this move leaves in the folder.
    let kept: TheFilesKept = match input.leaving {
        Some(supplied) => TheFilesKept::Files(supplied.clone()),
        None => the_files_a_folder_keeps(input.answer, source_folder),
    };
    // The leaving files, and nothing when the whole folder goes.
    let leaving_files: Option<TheFilesLeaving> = match kept {
        TheFilesKept::Files(files) => Some(files),
        TheFilesKept::NoFilesKept(_sentinel) => None,
    };
    // Whether this move carries the whole folder away.
    let the_folder_goes: bool = leaving_files
        .as_ref()
        .is_none_or(|files| return files.the_folder_goes);
    // Every placement, with staying files included when some stay.
    let every_placement: Vec<FilePlacement> = match &leaving_files {
        Some(files) => files.every_placement.clone(),
        None => input.answer.placements.clone(),
    };
    // The placements as this move writes them.
    let mut placements: Vec<FilePlacement> = every_placement;
    if input.level_take {
        for placement in &mut placements {
            placement.target = without_level(placement.target.as_str(), source_root);
        }
    }
    // The paths this move renames.
    let mut placement_moved: Vec<MovedPath> = Vec::new();
    for placement in &placements {
        if let Some(files) = &leaving_files
            && !files.sources.contains(&placement.source)
        {
            continue;
        }
        placement_moved.push(MovedPath {
            from: format!("src/{}", placement.source),
            to: format!("src/{}", placement.target),
        });
    }
    // The path pairs every line naming a moved file or folder needs.
    let mut paths: Vec<PathRewrite> = boundaries.rewrite_paths(&RewritePathsInput {
        placements: placements.as_slice(),
        old_folder: old_folder.as_str(),
        source_folder,
        source_root,
        level_take: input.level_take,
        the_folder_goes,
    });
    // The rewrites a line naming an old index's re-export needs.
    let reexports: Vec<PathRewrite> = boundaries.reexports_for_the_moved_indexes(&ReexportsInput {
        crate_root: input.options.crate_root.as_str(),
        answer: input.answer,
        placements: placements.as_slice(),
        leaving_files: leaving_files.as_ref(),
        old_folder: old_folder.as_str(),
        source_root,
    })?;
    // Each index the folder's own index was split into.
    let split_indexes: Vec<SplitIndexPlacement> = if !the_folder_goes {
        Vec::new()
    } else if input.level_take {
        input
            .answer
            .split_indexes
            .iter()
            .map(|split| {
                return SplitIndexPlacement {
                    source: split.source.clone(),
                    target_folder: split.target_folder.clone(),
                    target: without_level(split.target.as_str(), source_root),
                    module_path: split.module_path.clone(),
                    text: split.text.clone(),
                    carried: split.carried.clone(),
                    reexported_names: split.reexported_names.clone(),
                    old_paragraph: split.old_paragraph.clone(),
                    old_note_after_the_list: split.old_note_after_the_list.clone(),
                };
            })
            .collect()
    } else {
        input.answer.split_indexes.clone()
    };
    // Every path this move removes.
    let removed: Vec<String> = if !the_folder_goes {
        Vec::new()
    } else {
        input
            .answer
            .removed_indexes
            .iter()
            .map(|path| return format!("src/{path}"))
            .collect()
    };
    // Every folder this move carries away.
    let carried: Vec<CarriedFolder> = boundaries.carried_folders_of(paths.as_slice());
    // The source folders standing inside the moved folder.
    let child_folders: BTreeSet<String> = boundaries
        .source_folders_inside(input.options.crate_root.as_str(), source_folder)?;
    // The folder-and-module pairs a moved file's `#[path]` line declares.
    let declared_pairs: Vec<PathRewrite> = boundaries.declared_pairs_of_the_placed_files(
        &DeclaredPairsInput {
            crate_root: input.options.crate_root.as_str(),
            answer: input.answer,
            placements: placements.as_slice(),
            source_root,
        },
    )?;
    // The path each target folder has, and each placed file's folders.
    let maps: TheFolderMaps = the_folder_maps_of(&FolderMapsInput {
        placements: placements.as_slice(),
        placement_moved: placement_moved.as_slice(),
    });
    // Every nested folder of the moved folder, named whole.
    let nested: Vec<PathRewrite> = nested_folder_rewrites_of(
        &NestedFolderRewritesInput {
            placements: placements.as_slice(),
            source_folder,
            source_root,
            standing: paths.as_slice(),
        },
        boundaries,
    );
    for pair in nested {
        paths.push(pair);
    }
    // The rewrites above, longest old path first again.
    paths.sort_by(|left, right| {
        return right.from.len().cmp(&left.from.len());
    });
    return Ok(TheMovePaths {
        source_root: source_root.to_string(),
        level_take: input.level_take,
        group: input.group.clone(),
        old_folder,
        leaving_files,
        the_folder_goes,
        placements,
        placement_moved,
        paths,
        reexports,
        split_indexes,
        removed,
        carried,
        child_folders,
        declared_pairs,
        folder_paths: maps.folder_paths,
        module_paths: maps.module_paths,
        folder_of: maps.folder_of,
        new_path_of: maps.new_path_of,
    });
}
