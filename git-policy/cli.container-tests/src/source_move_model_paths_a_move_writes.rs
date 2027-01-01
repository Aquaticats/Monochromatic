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

/// Import the boundary traits and layout facts.
use crate::source_move_model_boundaries::DeclaredPairsInput;
/// What:
///  `ReexportsInput` is the inputs of the sibling re-export rewrite seam.
///  Its sibling `RewritePathsInput` is the inputs of the path rewrite seam.
/// Why:
///  the planner hands the boundary the inputs of the re-export rewrite it calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rewrites = boundaries.reexports({ crateRoot, answer, placements, leavingFiles, oldFolder, sourceRoot });
/// ```
use crate::source_move_model_boundaries::ReexportsInput;
/// What:
///  `RewritePathsInput` is the inputs of the sibling path rewrite seam.
///  Its sibling `ReexportsInput` is the inputs of the re-export rewrite instead.
/// Why:
///  the planner asks the boundary to rewrite every path pair of the placed files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pairs = boundaries.rewritePaths({ placements, oldFolder, sourceFolder, sourceRoot, levelTake, theFolderGoes });
/// ```
use crate::source_move_model_boundaries::RewritePathsInput;
/// What:
///  `SourceLayoutFacts` is the three layout facts the mover's readers share:
///  the program crate's name,
///  source folder and edition.
///  Its sibling `TheMovePathBoundaries` is the set of seams the planner calls.
/// Why:
///  the planner names each target folder's module path from those facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const layout: SourceLayoutFacts = { programCrate, sourceFolder, edition };
/// ```
use crate::source_move_model_boundaries::SourceLayoutFacts;
/// What:
///  `TheMovePathBoundaries` is every sibling seam the path planner calls in dependency order.
///  Its sibling `SourceLayoutFacts` is the layout facts rather than a seam.
/// Why:
///  the planner asks that one boundary for rewrites,
///  re-exports and declared pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const boundaries: TheMovePathBoundaries = concreteMovePathBoundaries;
/// ```
use crate::source_move_model_boundaries::TheMovePathBoundaries;
/// Import the files-kept reader and its sentinel.
use crate::source_move_model_files_a_folder_keeps::TheFilesKept;
/// What:
///  `TheFilesLeaving` is which files leave one folder,
///  with every file that stays beside them.
///  Its sibling `TheFilesKept` is the answer that includes the no-files-kept sentinel.
/// Why:
///  the planner rewrites the paths of the staying files too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const leaving: TheFilesLeaving = { sources, theFolderGoes };
/// ```
use crate::source_move_model_files_a_folder_keeps::TheFilesLeaving;
/// What:
///  `the_files_a_folder_keeps` answers which files a folder keeps standing in it.
///  Its sibling `TheFilesLeaving` is what leaves instead.
/// Why:
///  the planner asks whether a folder keeps files so it knows which placements stay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kept = theFilesAFolderKeeps({ answer, sourceFolder });
/// ```
use crate::source_move_model_files_a_folder_keeps::the_files_a_folder_keeps;
/// Import the folder-map and nested-folder rewrite builders.
use crate::source_move_model_folder_paths_of_a_move::FolderMapsInput;
/// What:
///  `NestedFolderRewritesInput` is the inputs of the nested-folder rewrite builder.
///  Its sibling `TheFolderMaps` is the maps the planner reads each file's folders from.
/// Why:
///  the planner asks for every folder standing inside the moved one once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nested = nestedFolderRewritesOf({ placements, sourceFolder, sourceRoot, standing });
/// ```
use crate::source_move_model_folder_paths_of_a_move::NestedFolderRewritesInput;
/// What:
///  `TheFolderMaps` is the maps a move reads a placed file's folders from:
///  target folder paths,
///  module paths and folder paths.
///  Its sibling `TheMovePaths` is every path the move writes.
/// Why:
///  every rewrite of a moved file's path is read from those maps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const maps: TheFolderMaps = theFolderMapsOf({ ... });
/// ```
use crate::source_move_model_folder_paths_of_a_move::TheFolderMaps;
/// What:
///  `nested_folder_rewrites_of` answers the whole path of every folder standing inside the moved folder,
///  once per folder.
///  Its sibling `the_folder_maps_of` answers the target folder paths instead.
/// Why:
///  a folder nested inside the moved one keeps its own path rewritten with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rewrites = nestedFolderRewritesOf({ ... });
/// ```
use crate::source_move_model_folder_paths_of_a_move::nested_folder_rewrites_of;
/// What:
///  `the_folder_maps_of` answers the path each target folder has after the move and each placed file's folders.
///  Its sibling `nested_folder_rewrites_of` answers the nested folders' rewrites instead.
/// Why:
///  the planner reads every rewrite from those maps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const maps = theFolderMapsOf({ placements, programCrate });
/// ```
use crate::source_move_model_folder_paths_of_a_move::the_folder_maps_of;
/// Import the path helpers.
use crate::source_move_model_path_of_each_move::last_segment;
/// What:
///  `without_level` is one path under `src/` with the source root's level taken off its front.
///  Its sibling `last_segment` is one path's final segment instead.
/// Why:
///  the planner spells each path under the crate's root after a level take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = withoutLevel({ path, sourceRoot, levelTake });
/// ```
use crate::source_move_model_path_of_each_move::without_level;
/// Import the shared options,
/// move-path and rewrite records.
use crate::source_move_model_records::CarriedFolder;
/// What:
///  `MoveOptions` is what the move was told to do:
///  its paths,
///  folders,
///  message and check command.
///  Its sibling `MovedPath` is one path before and after the move.
/// Why:
///  the planner reads the dry-run flag and source folder from the options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const options: MoveOptions = { crateRoot, sourceFolder, ... };
/// ```
use crate::source_move_model_records::MoveOptions;
/// What:
///  `MovedPath` is one path before and after the move,
///  each relative to the crate's root.
///  Its sibling `PathRewrite` is one textual rewrite of a path.
/// Why:
///  the planner lists every moved path the move writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const moved: MovedPath = { from, to };
/// ```
use crate::source_move_model_records::MovedPath;
/// What:
///  `PathRewrite` is one textual rewrite of a path naming a moved file or folder.
///  Its sibling `MovedPath` is the pair of ends rather than one rewrite.
/// Why:
///  the planner lists every path rewrite the move writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rewrites: PathRewrite[] = [];
/// ```
use crate::source_move_model_records::PathRewrite;
/// What:
///  `TargetBlock` is one target folder's block of the target tree's file-by-file page,
///  with its job sentence,
///  uses row and files.
///  Its sibling `MovedPath` is one moved path rather than a whole block.
/// Why:
///  the planner lists the target folders the move writes to from those blocks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const block: TargetBlock = blocks.get(target);
/// ```
use crate::source_move_model_records::TargetBlock;
/// Import placement records the plan embeds.
use crate::source_placement::FilePlacement;
/// What:
///  `PlacementAnswer` is every placement one read answered,
///  with the refused files and split indexes.
///  Its sibling `PlacementData` is the planning rows the placements came from.
/// Why:
///  the path planner reads the answer's placements to work out every rewrite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer: PlacementAnswer = readPlacement(...);
/// ```
use crate::source_placement::PlacementAnswer;
/// What:
///  `PlacementData` is the plan's placement data as the placement step holds it.
///  Its sibling `PlacementAnswer` is what placing one source folder's files answered.
/// Why:
///  the path planner hands the planning rows back to the file readers that need them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const data: PlacementData = readPlacementData({ path });
/// ```
use crate::source_placement::PlacementData;
/// What:
///  `SplitIndexPlacement` is one old index read into one new index for a target folder.
///  Its sibling `PlacementData` is the planning rows rather than a split index.
/// Why:
///  each split index's re-exported names are rewritten as the move plans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const split: SplitIndexPlacement = answer.splitIndexes[0];
/// ```
use crate::source_placement::SplitIndexPlacement;
/// Import the group record.
use crate::source_placement_group_record::TheGroupOfEachTargetFolder;
/// Import serialization support for the plan record.
use serde::Serialize;
/// Import sorted maps and sets for the plan.
use std::collections::BTreeMap;
/// What:
///  `BTreeSet` is a sorted set of written paths and names.
///  Its sibling `HashMap` would give those entries no stable order.
/// Why:
///  the path plan keeps each written path and each removed path once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const written = new Set<string>();
/// ```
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
    let reexports: Vec<PathRewrite> =
        boundaries.reexports_for_the_moved_indexes(&ReexportsInput {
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
    let child_folders: BTreeSet<String> =
        boundaries.source_folders_inside(input.options.crate_root.as_str(), source_folder)?;
    // The folder-and-module pairs a moved file's `#[path]` line declares.
    let declared_pairs: Vec<PathRewrite> =
        boundaries.declared_pairs_of_the_placed_files(&DeclaredPairsInput {
            crate_root: input.options.crate_root.as_str(),
            answer: input.answer,
            placements: placements.as_slice(),
            source_root,
        })?;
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
