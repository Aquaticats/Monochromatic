//! What:
//!  Concrete implementations of the sibling traits the move components call.
//! Why:
//!  Path planning,
//!  new-text rewriting,
//!  placement reading and plan application each declare typed seams,
//!  and this composition module connects each seam to the existing sibling implementation without copying its rules.

/// Import sorted sets for child folder records.
use std::collections::BTreeSet;
/// Import path types for absolute paths.
use std::path::Path;
/// Import the model error family.
use crate::source_move_model_error::{
    SourceFolderMoveRefusalError,
    SourceMoveError,
    SourceMoveFailure,
};
/// Import the model boundary traits and records.
use crate::source_move_model_boundaries::{
    DeclaredPairsInput,
    FolderModulePaths,
    MoveTargetChecks,
    ReexportsInput,
    RewritePathsInput,
    TheMovePathBoundaries,
};
/// Import the model record types.
use crate::source_move_model_records::{
    CarriedFolder,
    PathRewrite,
};
/// Import the placement records.
use crate::source_placement::PlacementAnswer;
/// Import the path rewrite family.
use crate::source_move_path_path_attributes_declared::declared_pairs_of_the_placed_files;
/// What:
///  `module_path_of_folder` turns one folder path into the `crate::` path its module has.
///  Its sibling `relative_posix` only makes a path relative and names no module.
/// Why:
///  the boundary adapter below answers a folder's module path with that one implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// modulePathOfFolder({ path, sourceRoot });
/// ```
use crate::source_move_path_paths::module_path_of_folder;
/// What:
///  `RewritePathsInput` is the input record of the path rewrite planner,
///  `carried_folders_of` names the folders a move carries
///  and `rewrite_paths` lists every path pair a moved file or folder needs.
///  Their sibling `PathRewritePathsInput` here is the same record renamed for this module.
/// Why:
///  the boundary adapter forwards the placement's path rewrite questions to them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pairs = rewritePaths({ ... });
/// ```
use crate::source_move_path_rewrites::{
    RewritePathsInput as PathRewritePathsInput,
    carried_folders_of,
    rewrite_paths,
};
/// Import the allow-list folder walker.
use crate::source_move_allow_folders::source_folders_inside;
/// Import the index re-export planner and its input record.
use crate::source_move_index_old_index_reexports::{
    ReexportsForTheMovedIndexesInput,
    reexports_for_the_moved_indexes,
};
/// Import the visibility collision checks.
use crate::source_move_visibility_taken_targets::{
    a_retired_index_whose_child_still_stands,
    refuse_collisions,
};
/// What:
///  `RetiredIndexReference` is one retired index's reference that the collision check reads,
///  answered with the same records the visibility module uses.
///  Its sibling a local record here would need a second conversion at each check.
/// Why:
///  the collision adapter builds the retired-index inputs from that reference type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const retired: RetiredIndexReference = { ... };
/// ```
use crate::source_move_visibility_types::RetiredIndexReference;
/// Import the index error family and leaving record.
use crate::source_move_index_types::{
    LeavingFiles as IndexLeavingFiles,
    SourceMoveIndexError as IndexError,
};
/// Import the path record family.
use crate::source_move_path_types::PathRewrite as PathPathRewrite;
/// Import the conversions that share record shapes.
use crate::source_move_composition_conversions::{
    index_leaving_files,
    model_carried_from_path,
    model_rewrite_from_index,
    model_rewrite_from_path,
    path_rewrite_from_model,
};

/// Map one index error into the shared move model error.
fn model_error_from_index(error: IndexError) -> SourceMoveError {
    return match error {
        IndexError::Refusal(message) => {
            SourceMoveError::Refusal(SourceFolderMoveRefusalError::new(message))
        }
        IndexError::Io(found) => SourceMoveError::Io(found),
        IndexError::PlacementData(found) => SourceMoveError::PlacementData(found),
        IndexError::Gate(message) => {
            SourceMoveError::Failure(SourceMoveFailure::new("NativeGateError", message))
        }
    };
}

/// Map one visibility error into the shared move model error.
fn model_error_from_visibility(
    error: crate::source_move_visibility_types::SourceMoveVisibilityError,
) -> SourceMoveError {
    return match error.name() {
        "SourceFolderMoveRefusalError" => {
            SourceMoveError::Refusal(SourceFolderMoveRefusalError::new(error.message().to_string()))
        }
        other => SourceMoveError::Failure(SourceMoveFailure::new(other, error.message().to_string())),
    };
}

/// What:
///  Connects the placement reader's two collision checks to the visibility checks.
/// Why:
///  Placement reading calls the taken-target and retired-index checks before answering.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { refuseCollisions, aRetiredIndexWhoseChildStillStands }
/// ```
pub struct ConcreteMoveTargetChecks;

/// What:
///  `impl MoveTargetChecks for ConcreteMoveTargetChecks` connects the placement reader's two collision checks to the visibility checks.
/// Why:
///  placement reading calls the taken-target and retired-index checks before answering,
///  and production answers them with the real visibility layer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ConcreteMoveTargetChecks implements MoveTargetChecks { ... }
/// ```
impl MoveTargetChecks for ConcreteMoveTargetChecks {
    /// Refuse two files at one target or a target path that already holds a file.
    fn refuse_collisions(
        &self,
        crate_root: &Path,
        answer: &PlacementAnswer,
    ) -> Result<(), SourceMoveError> {
        // Each placement as the visibility collision check reads it.
        let mut placements: Vec<crate::source_move_visibility_types::VisibilityPlacement> =
            Vec::new();
        for placement in &answer.placements {
            placements.push(crate::source_move_composition_conversions::visibility_placement(
                placement,
            ));
        }
        return refuse_collisions(crate_root, placements.as_slice())
            .map_err(|error| return model_error_from_visibility(error));
    }

    /// Answer the refusal sentence for a retired index whose child folder still stands.
    fn retired_index_whose_child_still_stands(
        &self,
        crate_root: &Path,
        answer: &PlacementAnswer,
    ) -> Result<String, SourceMoveError> {
        // Each placement as the retired-index check reads it.
        let mut placements: Vec<crate::source_move_visibility_types::VisibilityPlacement> =
            Vec::new();
        for placement in &answer.placements {
            placements.push(crate::source_move_composition_conversions::visibility_placement(
                placement,
            ));
        }
        // Each retired index with the child folders it declared.
        let mut retired: Vec<RetiredIndexReference> = Vec::new();
        for top in &answer.retired_index_top_docs {
            retired.push(RetiredIndexReference {
                source: top.source.clone(),
                folder: top.folder.clone(),
                children: top.children.clone(),
            });
        }
        return a_retired_index_whose_child_still_stands(
            crate_root,
            placements.as_slice(),
            retired.as_slice(),
        )
        .map_err(|error| return model_error_from_visibility(error));
    }
}

/// What:
///  Connects path planning's sibling seams to their existing implementations.
/// Why:
///  The path planner takes one boundary object for rewrites,
///  re-exports,
///  carried folders,
///  child folders and declared path pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const boundaries = { rewritePaths, reexportsForTheMovedIndexes, ... };
/// ```
pub struct ConcreteMovePathBoundaries;

/// What:
///  `impl FolderModulePaths for ConcreteMovePathBoundaries` gives the boundary adapter a folder's module path.
/// Why:
///  the model asks the boundary for that path when it rewrites a `crate::` reference,
///  and production answers from the path module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ConcreteMovePathBoundaries implements FolderModulePaths { ... }
/// ```
impl FolderModulePaths for ConcreteMovePathBoundaries {
    /// The folder path with the source root's level stripped.
    fn module_path_of_folder(
        &self,
        path: &str,
        source_root: &str,
    ) -> String {
        return module_path_of_folder(path, source_root);
    }
}

/// What:
///  `impl TheMovePathBoundaries for ConcreteMovePathBoundaries` gives the boundary adapter every path question a move asks.
/// Why:
///  the composition model reads path pairs,
///  reexports,
///  carried folders,
///  child folders and declared path pairs through this one boundary,
///  and production answers them with the real planners.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ConcreteMovePathBoundaries implements TheMovePathBoundaries { ... }
/// ```
impl TheMovePathBoundaries for ConcreteMovePathBoundaries {
    /// Every path pair a line naming a moved file or folder needs.
    fn rewrite_paths(
        &self,
        input: &RewritePathsInput<'_>,
    ) -> Vec<PathRewrite> {
        // The path planner input with the same fields.
        let request: PathRewritePathsInput<'_> = PathRewritePathsInput {
            placements: input.placements,
            old_folder: input.old_folder,
            source_folder: input.source_folder,
            source_root: input.source_root,
            level_take: input.level_take,
            the_folder_goes: input.the_folder_goes,
        };
        return rewrite_paths(&request)
            .into_iter()
            .map(|rewrite| return model_rewrite_from_path(rewrite))
            .collect();
    }

    /// Every path pair a line naming an old index's re-export needs.
    fn reexports_for_the_moved_indexes(
        &self,
        input: &ReexportsInput<'_>,
    ) -> Result<Vec<PathRewrite>, SourceMoveError> {
        // The leaving record in the index planner's shape.
        let leaving: Option<IndexLeavingFiles> = input
            .leaving_files
            .map(|files| return index_leaving_files(files));
        // The index planner input.
        let request = ReexportsForTheMovedIndexesInput {
            crate_root: Path::new(input.crate_root),
            answer: input.answer,
            placements: input.placements,
            leaving_files: leaving.as_ref(),
            old_folder: input.old_folder,
            source_root: input.source_root,
        };
        return reexports_for_the_moved_indexes(&request)
            .map(|rewrites| {
                return rewrites
                    .into_iter()
                    .map(|rewrite| return model_rewrite_from_index(rewrite))
                    .collect();
            })
            .map_err(|error| return model_error_from_index(error));
    }

    /// Every folder the move carries away,
    /// folded from whole-path rewrites.
    fn carried_folders_of(
        &self,
        paths: &[PathRewrite],
    ) -> Vec<CarriedFolder> {
        // The rewrites in the path family's shape.
        let converted: Vec<PathPathRewrite> = paths
            .iter()
            .map(|path| return path_rewrite_from_model(path))
            .collect();
        return carried_folders_of(converted.as_slice())
            .into_iter()
            .map(|folder| return model_carried_from_path(folder))
            .collect();
    }

    /// Every source folder standing directly inside the moved folder.
    fn source_folders_inside(
        &self,
        crate_root: &str,
        folder: &str,
    ) -> Result<BTreeSet<String>, SourceMoveError> {
        // The ordered set the allow-list walker answers.
        let found = source_folders_inside(Path::new(crate_root), folder)
            .map_err(|error| return SourceMoveError::Io(error))?;
        return Ok(found.iter().cloned().collect());
    }

    /// Every folder-and-module pair a moved file's `#[path]` line declares.
    fn declared_pairs_of_the_placed_files(
        &self,
        input: &DeclaredPairsInput<'_>,
    ) -> Result<Vec<PathRewrite>, SourceMoveError> {
        return declared_pairs_of_the_placed_files(
            Path::new(input.crate_root),
            input.answer,
            input.placements,
            input.source_root,
        )
        .map(|pairs| {
            return pairs
                .into_iter()
                .map(|pair| return model_rewrite_from_path(pair))
                .collect();
        })
        .map_err(|error| return SourceMoveError::Io(error));
    }
}
