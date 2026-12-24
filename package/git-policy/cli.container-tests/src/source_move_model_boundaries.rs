//! What:
//!  Typed integration seams for the sibling modules the source move model calls.
//! Why:
//!  This group ports the shared data model and the placement,
//!  target-block,
//!  folder-file and path-planner modules only,
//!  while siblings port the path rewrites,
//!  re-exports,
//!  source-folder walk,
//!  collisions,
//!  layout reader and test-file predicate.
//!  Each seam keeps its narrow inputs and typed answer so the caller supplies
//!  the sibling implementation without a second copy here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { rewritePaths } from './native-source-folder-move-the-path-rewrites-of-a-move.ts';
//! ```

/// Import the mover's refusal and shared error types.
use crate::source_move_model_error::SourceMoveError;
/// What:
///  `SourceMoveFailure` is a named failure an integration seam returned.
///  Its sibling `SourceMoveError` is the wider error that carries it.
/// Why:
///  the layout seam and the text seams return this failure when a sibling module refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new NativeGateError(message);
/// ```
use crate::source_move_model_error::SourceMoveFailure;
/// Import the files-leaving record a re-export seam reads.
use crate::source_move_model_files_a_folder_keeps::TheFilesLeaving;
/// Import the path and folder records the seams answer.
use crate::source_move_model_records::CarriedFolder;
/// What:
///  `PathRewrite` is one textual rewrite of a path naming a moved file or folder.
///  Its sibling `CarriedFolder` is one folder a move carries away rather than one rewrite.
/// Why:
///  the path rewrite seam answers its rewrites in this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rewrites: PathRewrite[] = [];
/// ```
use crate::source_move_model_records::PathRewrite;
/// Import the placement answer and file records the seams pass.
use crate::source_placement::FilePlacement;
/// What:
///  `PlacementAnswer` is every placement one read answered,
///  with the target folders and split indexes the move will write.
///  Its sibling `FilePlacement` is one placed file inside it.
/// Why:
///  the path and re-export seams take the whole answer and its placements.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer: PlacementAnswer = readPlacement(...);
/// ```
use crate::source_placement::PlacementAnswer;
/// Import serialization support for the layout record.
use serde::Serialize;
/// Import sorted sets for child folders.
use std::collections::BTreeSet;
/// Import paths for filesystem seams.
use std::path::Path;

/// What:
///  The few source-layout facts the mover's readers and path planner need.
/// Why:
///  The layout reader is owned by a sibling module,
///  so this group takes its facts through one narrow trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SourceLayout = { programCrate: string; sourceFolder: string; edition: string };
/// ```
pub trait SourceLayoutFacts {
    /// The program crate's name as the planning data spells it.
    fn program_crate(&self) -> &str;
    /// The crate's source root path under `src/`.
    fn source_folder(&self) -> &str;
    /// The crate's Rust edition the formatter is given.
    fn edition(&self) -> &str;
}

/// What:
///  The three layout facts the mover's readers and path planner share.
/// Why:
///  The layout reader is owned by a sibling module,
///  so this record is this group's typed integration point for its answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SourceLayout = { programCrate: string; sourceFolder: string; edition: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceLayoutRecord {
    /// The program crate's name as the planning data spells it.
    pub program_crate: String,
    /// The crate's source root path under `src/`.
    pub source_folder: String,
    /// The crate's Rust edition the formatter is given.
    pub edition: String,
}

/// The layout facts of the concrete record.
impl SourceLayoutFacts for SourceLayoutRecord {
    /// The program crate's name.
    fn program_crate(&self) -> &str {
        return self.program_crate.as_str();
    }

    /// The crate's source root path under `src/`.
    fn source_folder(&self) -> &str {
        return self.source_folder.as_str();
    }

    /// The crate's Rust edition.
    fn edition(&self) -> &str {
        return self.edition.as_str();
    }
}

/// What:
///  The seam that reads a crate's source layout.
/// Why:
///  `readLayout` resolves the default libraries path and hands the three paths to the sibling source-layout reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReadsTheSourceLayout = (input: { crateRoot; dataPath; liftsPath }) => Promise<SourceLayout>;
/// ```
pub trait ReadsTheSourceLayout {
    /// Read the layout from the crate's manifest,
    /// data and libraries file.
    fn read_source_layout(
        &self,
        crate_root: &Path,
        data_path: &Path,
        lifts_path: &Path,
    ) -> Result<SourceLayoutRecord, SourceMoveFailure>;
}

/// What:
///  The two collision checks a placement reader calls before answering.
/// Why:
///  The refusing-a-taken-target module is a sibling port,
///  so the placement reader calls these two narrow checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MoveTargetChecks = { refuseCollisions; aRetiredIndexWhoseChildStillStands };
/// ```
pub trait MoveTargetChecks {
    /// Refuse two files at one target name or a target path that already holds a file.
    fn refuse_collisions(
        &self,
        crate_root: &Path,
        answer: &PlacementAnswer,
    ) -> Result<(), SourceMoveError>;
    /// Return the refusal sentence for a retired index whose child folder still stands.
    fn retired_index_whose_child_still_stands(
        &self,
        crate_root: &Path,
        answer: &PlacementAnswer,
    ) -> Result<String, SourceMoveError>;
}

/// What:
///  Whether one path is a file only tests compile.
/// Why:
///  The target-folder file list and the mounted test-only names read this sibling predicate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TestFileNames = (input: { path: string }) => boolean;
/// ```
pub trait TestFileNames {
    /// Whether the path under the crate's root is a test-only file.
    fn is_a_test_file(
        &self,
        path: &str,
    ) -> bool;
}

/// What:
///  Reading one file's text,
///  with a missing path answering nothing.
/// Why:
///  `filesStandingBeside` reads files beside a standing index through the
///  sibling `textOrNothing` helper without copying its error policy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReadsTextOrNothing = (path: string) => Promise<string | typeof NO_FILE_AT_THE_PATH>;
/// ```
pub trait ReadsTextOrNothing {
    /// Read the file's text,
    /// or nothing when the kernel says the path is missing.
    fn text_or_nothing(
        &self,
        path: &Path,
    ) -> Result<Option<String>, std::io::Error>;
}

/// What:
///  The module path a folder's path under `src/` spells.
/// Why:
///  Nested-folder rewrites omit the source root's own level from the path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderModulePaths = (input: { path: string; sourceRoot: string }) => string;
/// ```
pub trait FolderModulePaths {
    /// The folder's path with the source root's level stripped.
    fn module_path_of_folder(
        &self,
        path: &str,
        source_root: &str,
    ) -> String;
}

/// What:
///  The inputs of the sibling `rewritePaths` seam.
/// Why:
///  The path planner hands the placed files and the folder names to the rewrite planner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RewritePathsInput = { placements; oldFolder; sourceFolder; sourceRoot; levelTake; theFolderGoes };
/// ```
pub struct RewritePathsInput<'a> {
    /// Every placed file with the level taken off its target when the level goes.
    pub placements: &'a [FilePlacement],
    /// The old folder's own name.
    pub old_folder: &'a str,
    /// The source folder's path under `src/`.
    pub source_folder: &'a str,
    /// The crate's source root under `src/`.
    pub source_root: &'a str,
    /// Whether this move takes the source root's own level.
    pub level_take: bool,
    /// Whether this move carries the whole folder away.
    pub the_folder_goes: bool,
}

/// What:
///  The inputs of the sibling re-export rewrite seam.
/// Why:
///  Paths naming items the old index re-exported must move to the folders that carry them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReexportsInput = { crateRoot; answer; placements; leavingFiles?; oldFolder; sourceRoot };
/// ```
pub struct ReexportsInput<'a> {
    /// The crate's root.
    pub crate_root: &'a str,
    /// What placing the folder's files answered.
    pub answer: &'a PlacementAnswer,
    /// Every placed file with the level taken off its target when the level goes.
    pub placements: &'a [FilePlacement],
    /// The files the folder keeps,
    /// when it keeps any.
    pub leaving_files: Option<&'a TheFilesLeaving>,
    /// The old folder's own name.
    pub old_folder: &'a str,
    /// The crate's source root under `src/`.
    pub source_root: &'a str,
}

/// What:
///  The inputs of the sibling declared-path-pair seam.
/// Why:
///  A `#[path]` declaration can give a moved file a name its module does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DeclaredPairsInput = { crateRoot; answer; placements; sourceRoot };
/// ```
pub struct DeclaredPairsInput<'a> {
    /// The crate's root.
    pub crate_root: &'a str,
    /// What placing the folder's files answered.
    pub answer: &'a PlacementAnswer,
    /// Every placed file with the level taken off its target when the level goes.
    pub placements: &'a [FilePlacement],
    /// The crate's source root under `src/`.
    pub source_root: &'a str,
}

/// What:
///  Every sibling seam the path planner calls in dependency order.
/// Why:
///  One boundary object lets a caller supply the sibling modules while tests
///  record the captured TypeScript answers for each seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheMovePathBoundaries = { rewritePaths; reexportsForTheMovedIndexes; carriedFoldersOf; sourceFoldersInside; declaredPairsOfThePlacedFiles; modulePathOfFolder };
/// ```
pub trait TheMovePathBoundaries: FolderModulePaths {
    /// Every path pair a line naming a moved file or folder needs.
    fn rewrite_paths(
        &self,
        input: &RewritePathsInput<'_>,
    ) -> Vec<PathRewrite>;
    /// Every path pair a line naming an old index's re-export needs.
    fn reexports_for_the_moved_indexes(
        &self,
        input: &ReexportsInput<'_>,
    ) -> Result<Vec<PathRewrite>, SourceMoveError>;
    /// Every folder the move carries away,
    /// read from whole-path rewrites.
    fn carried_folders_of(
        &self,
        paths: &[PathRewrite],
    ) -> Vec<CarriedFolder>;
    /// Every source folder standing directly inside the moved folder.
    fn source_folders_inside(
        &self,
        crate_root: &str,
        folder: &str,
    ) -> Result<BTreeSet<String>, SourceMoveError>;
    /// Every folder-and-module pair a moved file's `#[path]` line declares.
    fn declared_pairs_of_the_placed_files(
        &self,
        input: &DeclaredPairsInput<'_>,
    ) -> Result<Vec<PathRewrite>, SourceMoveError>;
}
