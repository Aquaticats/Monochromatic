//! What:
//!  The typed boundary values and callbacks a caller connects to the concrete source-layout reader,
//!  dirty-tree guard and source movers.
//! Why:
//!  The shared source-move model and the concrete movers are written by sibling port groups,
//!  so this group supplies the sweep and runner logic and receives one typed callback for each outside operation.
//!  Field names follow TypeScript camelCase on the wire and Rust snake_case in code.

/// Import the boundary failure type.
use crate::source_move_sweep_failure::SweepFailure;
/// Import the placement answer a placement callback returns.
use crate::source_placement::PlacementAnswer;

/// The two crate-layout names the sweep and runners read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { readonly programCrate: string; readonly sourceFolder: string }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutNames {
    /// The program crate's name,
    /// as the planning data spells it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// layout.programCrate
    /// ```
    pub program_crate: String,
    /// The source root's path under `src/`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// layout.sourceFolder
    /// ```
    pub source_folder: String,
}

/// What one layout read is given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { readonly crateRoot: string; readonly dataPath: string; readonly liftsPath?: string }
/// ```
pub struct LayoutRequest<'a> {
    /// The crate's root.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// crateRoot
    /// ```
    pub crate_root: &'a str,
    /// The planning data file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// dataPath
    /// ```
    pub data_path: &'a str,
    /// The lifts file,
    /// when the run names one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// liftsPath
    /// ```
    pub lifts_path: Option<&'a str>,
}

/// What one folder move,
/// dirty-tree guard or placement read is given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Omit<MoveOptions, 'sourceFolder'> & { readonly sourceFolder: string }
/// ```
pub struct MoveCall<'a> {
    /// The crate's root.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.crateRoot
    /// ```
    pub crate_root: &'a str,
    /// The repository's root.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.repositoryRoot
    /// ```
    pub repository_root: &'a str,
    /// The source folder's path under `src/`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.sourceFolder
    /// ```
    pub source_folder: &'a str,
    /// The files a file-keyed move takes out of the folder,
    /// when named.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.files
    /// ```
    pub files: Option<&'a [String]>,
    /// The planning data file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.dataPath
    /// ```
    pub data_path: &'a str,
    /// The decided rows folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.decidedPath
    /// ```
    pub decided_path: &'a str,
    /// The target tree's file-by-file page.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.targetTreeFilesPath
    /// ```
    pub target_tree_files_path: &'a str,
    /// Whether the move writes nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.dryRun
    /// ```
    pub dry_run: bool,
    /// The check command to run before the commit,
    /// when one is named.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.checkCommand
    /// ```
    pub check_command: Option<&'a str>,
    /// The commit message,
    /// when the run has one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.message
    /// ```
    pub message: Option<&'a str>,
    /// The lifts file,
    /// when the run names one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.liftsPath
    /// ```
    pub lifts_path: Option<&'a str>,
    /// The group file,
    /// when the run names one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.groupPath
    /// ```
    pub group_path: Option<&'a str>,
    /// Folders beside the crate whose files name moved paths.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// options.besideTheCrate
    /// ```
    pub beside_the_crate: &'a [String],
}

/// The callbacks a sweep run connects to the layout reader,
/// dirty-tree guard,
/// placement reader and concrete folder mover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { readLayout, refuseDirtyTree, readPlacement, moveSourceFolder }
/// ```
pub struct SweepCallbacks<'a, R> {
    /// Reads the crate layout from the manifest and planning data.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readLayout
    /// ```
    pub read_layout:
        &'a mut dyn for<'r> FnMut(&LayoutRequest<'r>) -> Result<LayoutNames, SweepFailure>,
    /// Refuses a tree holding uncommitted paths,
    /// when one does.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// refuseDirtyTree
    /// ```
    pub refuse_dirty_tree: &'a mut dyn for<'r> FnMut(
        &MoveCall<'r>,
        &str,
    ) -> Result<(), SweepFailure>,
    /// Reads one source folder's placement answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readPlacement
    /// ```
    pub read_placement: &'a mut dyn for<'r> FnMut(
        &MoveCall<'r>,
    ) -> Result<PlacementAnswer, SweepFailure>,
    /// Moves one source folder and answers its report.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// moveSourceFolder
    /// ```
    pub move_source_folder:
        &'a mut dyn for<'r> FnMut(&MoveCall<'r>) -> Result<R, SweepFailure>,
}

/// The callbacks a file-keyed run connects to the layout reader,
/// dirty-tree guard and concrete file mover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { readLayout, refuseDirtyTree, moveSourceFiles }
/// ```
pub struct SourceFileCallbacks<'a, R> {
    /// Reads the crate layout.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readLayout
    /// ```
    pub read_layout:
        &'a mut dyn for<'r> FnMut(&LayoutRequest<'r>) -> Result<LayoutNames, SweepFailure>,
    /// Refuses a dirty tree before one folder's files move.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// refuseDirtyTree
    /// ```
    pub refuse_dirty_tree: &'a mut dyn for<'r> FnMut(
        &MoveCall<'r>,
        &str,
    ) -> Result<(), SweepFailure>,
    /// Moves one folder's named or misplaced files.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// moveSourceFiles
    /// ```
    pub move_source_files:
        &'a mut dyn for<'r> FnMut(&MoveCall<'r>) -> Result<R, SweepFailure>,
}

/// The callbacks a single-folder run connects to the layout reader,
/// dirty-tree guard and concrete folder mover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { readLayout, refuseDirtyTree, moveSourceFolder }
/// ```
pub struct SourceFolderCallbacks<'a, R> {
    /// Reads the crate layout.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readLayout
    /// ```
    pub read_layout:
        &'a mut dyn for<'r> FnMut(&LayoutRequest<'r>) -> Result<LayoutNames, SweepFailure>,
    /// Refuses a dirty tree before the folder moves.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// refuseDirtyTree
    /// ```
    pub refuse_dirty_tree: &'a mut dyn for<'r> FnMut(
        &MoveCall<'r>,
        &str,
    ) -> Result<(), SweepFailure>,
    /// Moves the one source folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// moveSourceFolder
    /// ```
    pub move_source_folder:
        &'a mut dyn for<'r> FnMut(&MoveCall<'r>) -> Result<R, SweepFailure>,
}
