//! What:
//!  The typed inputs and collaborator points the new-text pass reads.
//! Why:
//!  The widening,
//!  parent-dropping and crate-root text transforms belong to sibling port groups,
//!  so the new-text pass takes them as a typed trait boundary.
//!  Captured from `native-source-folder-move-the-new-text-of-every-file.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import type { MoveOptions, TheMovePaths, TheMoveTexts } from './native-source-folder-move-types.ts';
//! ```

/// Import the narrow records and errors.
use crate::source_move_path_types::{
    CarriedFolder,
    MovedPath,
    PathRewrite,
    RewrittenFile,
    SourceMovePathError,
    Widened,
    WidenedField,
};
/// Import the shared placement record.
use crate::source_placement::FilePlacement;
/// Import the group record type the crate-root collaborator receives.
use crate::source_placement_group_record::TheGroupOfEachTargetFolder;
/// Import paths for the crate root.
use std::path::Path;
/// Import the owned path type for beside-the-crate folders.
use std::path::PathBuf;

/// What one widening collaborator is handed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WidenRequest = { text: string; source: string; placement: FilePlacement; folderOf: ReadonlyMap<string, string>; oldSourceText: ReadonlyMap<string, string>; movedSources?: ReadonlySet<string> };
/// ```
pub struct WidenRequest<'a> {
    /// The file's text after the path rewrites.
    pub text: &'a str,
    /// The file's path under the crate's root before the move.
    pub source: &'a str,
    /// The file's placement.
    pub placement: &'a FilePlacement,
    /// The target folder of each placed file.
    pub folder_of: &'a [(String, String)],
    /// Every source file's old text read so far.
    pub old_source_text: &'a [(String, String)],
    /// The files a move of some files takes out of the folder.
    pub moved_sources: Option<&'a [String]>,
}

/// What one widening collaborator answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WideningAnswer = { text: string; widened: readonly Widened[]; fields: readonly WidenedField[] };
/// ```
pub struct WideningAnswer {
    /// The widened file text.
    pub text: String,
    /// Every widened item.
    pub widened: Vec<Widened>,
    /// Every widened field.
    pub fields: Vec<WidenedField>,
}

/// What the crate-root collaborator is handed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CrateRootTextRequest = { text: string; crateRoot: string; oldFolder: string; placements: readonly FilePlacement[]; group: TheGroupOfEachTargetFolder; theFolderGoes: boolean; leavingFiles?: { sources: readonly string[] } };
/// ```
pub struct CrateRootTextRequest<'a> {
    /// The crate root's text after the path rewrites.
    pub text: &'a str,
    /// The crate's root.
    pub crate_root: &'a Path,
    /// The old folder's own name.
    pub old_folder: &'a str,
    /// Every placement the move writes.
    pub placements: &'a [FilePlacement],
    /// The shelf each target folder stands under.
    pub group: &'a TheGroupOfEachTargetFolder,
    /// Whether the move carries the folder away.
    pub the_folder_goes: bool,
    /// The source paths a move of some files leaves in the folder.
    pub leaving_sources: Option<&'a [String]>,
}

/// The sibling transforms that the new-text pass calls at the same points.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MoveTextCollaborators = { widen(request: WidenRequest): WideningAnswer; dropOneParent(text: string, path: string): string; crateRootText(request: CrateRootTextRequest): Promise<string> };
/// ```
pub trait MoveTextCollaborators {
    /// Widen the items a user reaches from another target folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// widenedTextOf({ text, source, placement, folderOf, oldSourceText, movedSources });
    /// ```
    fn widen(
        &self,
        request: WidenRequest<'_>,
    ) -> Result<WideningAnswer, SourceMovePathError>;
    /// Remove one `../` from paths that climb out of `src/` when the level goes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// dropOneParent({ text, path });
    /// ```
    fn drop_one_parent(
        &self,
        text: &str,
        path: &str,
    ) -> String;
    /// Rewrite the crate root's own declarations.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// theCrateRootsTextOf({ text, crateRoot, oldFolder, placements, group, theFolderGoes, leavingFiles });
    /// ```
    fn crate_root_text(
        &self,
        request: CrateRootTextRequest<'_>,
    ) -> Result<String, SourceMovePathError>;
}

/// The crate-level options the new-text pass reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NewTextOptions = { crateRoot: string; sourceFolder: string; besideTheCrate?: readonly string[] };
/// ```
pub struct NewTextOptions<'a> {
    /// The crate's root.
    pub crate_root: &'a Path,
    /// The source folder's path under `src/`.
    pub source_folder: &'a str,
    /// Folders beside the crate whose TypeScript names sources.
    pub beside_the_crate: &'a [PathBuf],
}

/// The narrow path records the new-text pass reads from the move plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheMovePathsInput = { sourceRoot: string; levelTake: boolean; group: TheGroupOfEachTargetFolder; oldFolder: string; leavingSources?: readonly string[]; theFolderGoes: boolean; placements: readonly FilePlacement[]; placementMoved: readonly MovedPath[]; paths: readonly PathRewrite[]; reexports: readonly PathRewrite[]; removed: readonly string[]; carried: readonly CarriedFolder[]; childFolders: ReadonlySet<string>; declaredPairs: readonly PathRewrite[]; folderOf: ReadonlyMap<string, string>; newPathOf: ReadonlyMap<string, string> };
/// ```
pub struct TheMovePathsInput<'a> {
    /// The crate's source root under `src/`.
    pub source_root: &'a str,
    /// Whether this move also takes the source root's own level.
    pub level_take: bool,
    /// The shelf each target folder stands under.
    pub group: &'a TheGroupOfEachTargetFolder,
    /// The old folder's own name.
    pub old_folder: &'a str,
    /// The source paths a move of some files leaves in the folder.
    pub leaving_sources: Option<&'a [String]>,
    /// Whether this move carries the whole folder away.
    pub the_folder_goes: bool,
    /// Every placed file.
    pub placements: &'a [FilePlacement],
    /// The paths the move renames.
    pub placement_moved: &'a [MovedPath],
    /// Every path pair the move rewrites.
    pub paths: &'a [PathRewrite],
    /// The re-export rewrites.
    pub reexports: &'a [PathRewrite],
    /// Every path the move removes.
    pub removed: &'a [String],
    /// Every folder the move carries away.
    pub carried: &'a [CarriedFolder],
    /// The folders standing inside the moved one.
    pub child_folders: &'a [String],
    /// The declared `#[path]` module pairs.
    pub declared_pairs: &'a [PathRewrite],
    /// The target folder of each placed file,
    /// by its path under the crate root.
    pub folder_of: &'a [(String, String)],
    /// The old path of each moved file and its new path.
    pub new_path_of: &'a [(String, String)],
}

/// Every text a move writes,
/// and what each rewrite reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheMoveTexts = { texts: Map<string, string>; rewritten: readonly RewrittenFile[]; widened: readonly Widened[]; widenedFields: readonly WidenedField[]; newSourceText: ReadonlyMap<string, string>; oldSourceText: ReadonlyMap<string, string> };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TheMoveTexts {
    /// Every file's new text,
    /// keyed by its path after the move.
    pub texts: Vec<(String, String)>,
    /// Every file outside the moved folder whose text changed.
    pub rewritten: Vec<RewrittenFile>,
    /// Every item the move widened.
    pub widened: Vec<Widened>,
    /// Every field the move widened.
    pub widened_fields: Vec<WidenedField>,
    /// Every source file's text after the move,
    /// keyed before the move.
    pub new_source_text: Vec<(String, String)>,
    /// Every source file's text before the move.
    pub old_source_text: Vec<(String, String)>,
}
