//! What:
//!  Shared records,
//!  refusals and public surface of the source-folder placement cycle.
//! Why:
//!  The placement readers and row rules pass the same typed planning rows,
//!  source files and answers between each other,
//!  and the command refuses a data shape or placement it cannot answer from.
//!  Captured from `package/git-policy/cli/bin/native-source-folder-placement.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { placeSourceFiles, readPlacementData } from './native-source-folder-placement.ts';
//! ```

/// Import serialization support for the fixture-checked record shapes.
use serde::Serialize;
/// Import the group record the path rules read.
use crate::source_placement_group_record::TheGroupOfEachTargetFolder;
/// Import sorted maps for decided rows.
use std::collections::BTreeMap;
/// Import formatting for the data-refusal sentence.
use std::fmt;

/// One row of the planning data's `placements` map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlacementRow = { crate: string; folder: string; file: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlacementRow {
    /// The plan's crate name,
    /// renamed because `crate` is a Rust keyword.
    #[serde(rename = "crate")]
    pub crate_name: String,
    /// The target folder under the crate's `src`.
    pub folder: String,
    /// The new file name without `.rs`.
    pub file: String,
}

/// One target of a source folder's `folder_placement` entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderTarget = { target: string; files: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FolderTarget {
    /// The target folder written `crate/folder`.
    pub target: String,
    /// How many of the folder's files the row accounts for.
    pub files: usize,
}

/// The folder a file stands in and the targets the data gives that folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheFolderAFileStandsIn = { folder: string; targets: FolderTarget[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TheFolderAFileStandsIn {
    /// The folder's path under `src/`.
    pub folder: String,
    /// The targets the planning data gives the folder.
    pub targets: Vec<FolderTarget>,
}

/// Everything the placement reading takes from the planning data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlacementData = {
///   placements: Map<string, PlacementRow>;
///   folderPlacement: Map<string, FolderTarget[]>;
///   newTargetFolders: Map<string, string>;
///   rowsWhoseFileIsGone: string[];
///   itemPlacements: Map<string, string>;
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlacementData {
    /// Each module's row keyed by module name.
    pub placements: std::collections::BTreeMap<String, PlacementRow>,
    /// Each source folder's target list keyed by its path under `src/`.
    pub folder_placement: std::collections::BTreeMap<String, Vec<FolderTarget>>,
    /// Each target folder's job sentence keyed by `crate/folder`.
    pub new_target_folders: std::collections::BTreeMap<String, String>,
    /// Rows whose file the tree no longer holds.
    pub rows_whose_file_is_gone: Vec<String>,
    /// Single item targets keyed as the data writes them.
    pub item_placements: std::collections::BTreeMap<String, String>,
}

/// One Rust source file of a source folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SourceFile = { path: string; module: string; text: string; sidecar: boolean; testTarget: boolean; declaredBy: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceFile {
    /// The file's path under `src/`.
    pub path: String,
    /// The module name without `.rs`.
    pub module: String,
    /// The file's whole text.
    pub text: String,
    /// Whether the file name ends in `_tests.rs`.
    pub sidecar: bool,
    /// Whether the manifest names the file as a test target root.
    pub test_target: bool,
    /// The files whose `#[path]` lines name this file.
    pub declared_by: Vec<String>,
}

/// One file's placement,
/// with its target and placing rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FilePlacement = { source: string; module: string; target: string; targetModule: string; targetFolder: string; modulePath: string; shelf?: string; crate: string; rule: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FilePlacement {
    /// The file's path under `src/`.
    pub source: String,
    /// Its module name today.
    pub module: String,
    /// Its path under `src/` after the move.
    pub target: String,
    /// The module name after the move.
    pub target_module: String,
    /// The target folder's name under `src`.
    pub target_folder: String,
    /// The `crate::` path segment of the target folder.
    pub module_path: String,
    /// The shelf the target folder stands under,
    /// when it has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shelf: Option<String>,
    /// The crate the file goes to.
    #[serde(rename = "crate")]
    pub crate_name: String,
    /// One sentence naming the rule that placed the file.
    pub rule: String,
}

/// One file the data places nothing for,
/// with its refusal sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RefusedFile = { source: string; message: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RefusedFile {
    /// The file's path under `src/`.
    pub source: String,
    /// The refusal naming the file and what is wrong.
    pub message: String,
}

/// One old index read into one new index for a target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SplitIndexPlacement = { source: string; targetFolder: string; target: string; modulePath: string; text: string; carried: string[]; reexportedNames: string[]; oldParagraph: string; oldNoteAfterTheList: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SplitIndexPlacement {
    /// The old index's path under `src/`.
    pub source: String,
    /// The target folder's name under `src`.
    pub target_folder: String,
    /// The new index's path under `src/`.
    pub target: String,
    /// The `crate::` path segment of the target folder.
    pub module_path: String,
    /// The new index's whole text.
    pub text: String,
    /// The body lines carried by the new index.
    pub carried: Vec<String>,
    /// The names the old index re-exports into this folder.
    pub reexported_names: Vec<String>,
    /// The old index's top-doc paragraph.
    pub old_paragraph: String,
    /// The old top doc's note after its list.
    pub old_note_after_the_list: String,
}

/// One old index retired with its whole top doc kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RetiredIndexTopDoc = { source: string; folder: string; children: string[]; topDoc: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RetiredIndexTopDoc {
    /// The old index's path under `src/`.
    pub source: String,
    /// The folder the index stood in.
    pub folder: String,
    /// The child folders its `mod` lines declared.
    pub children: Vec<String>,
    /// Its paragraph,
    /// note and pseudocode fence.
    pub top_doc: String,
}

/// What placing one source folder's files answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlacementAnswer = { placements: FilePlacement[]; refused: RefusedFile[]; targetFolders: string[]; splitIndexes: SplitIndexPlacement[]; removedIndexes: string[]; retiredIndexTopDocs: RetiredIndexTopDoc[]; reportedTargetFolders: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlacementAnswer {
    /// Every file a row or rule places.
    pub placements: Vec<FilePlacement>,
    /// Every file nothing places.
    pub refused: Vec<RefusedFile>,
    /// The target folders the placed files go to.
    pub target_folders: Vec<String>,
    /// Each index the folder's index was split into.
    pub split_indexes: Vec<SplitIndexPlacement>,
    /// Every old index a split replaced.
    pub removed_indexes: Vec<String>,
    /// Each old index retired without carried lines.
    pub retired_index_top_docs: Vec<RetiredIndexTopDoc>,
    /// Every target folder a split reported without refusing.
    pub reported_target_folders: Vec<String>,
}

/// One file's placement or the sentence refusing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlacementResult = FilePlacement | string;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlacementResult {
    /// The file's placement.
    Placed(
        /// The path,
        /// module path and shelf the file takes after the move.
        FilePlacement,
    ),
    /// The sentence refusing the file.
    Refused(
        /// The refusal sentence naming the file and the rule that refused it.
        String,
    ),
}

/// One file's placement row and the sentence naming its rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlacementRowAnswer = { row: PlacementRow; rule: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacementRowAnswer {
    /// The row the placement goes by.
    pub row: PlacementRow,
    /// The rule sentence that chose the row.
    pub rule: String,
}

/// Where one file goes,
/// as a row,
/// a split,
/// a refusal or its own rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OneFilesPlacement = PlacementRowAnswer | { refusal: string } | { splitsInto: string[] } | { byItsOwnRules: true };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OneFilesPlacement {
    /// The row and rule that place the file.
    Row(
        /// The row and the rule sentence that chose it.
        PlacementRowAnswer,
    ),
    /// A sentence refusing the file.
    Refusal(
        /// The refusal sentence naming the file and why no rule places it.
        String,
    ),
    /// The target folders an old index is split into.
    SplitsInto(
        /// The `crate/folder` names of the target folders,
        /// in sorted order.
        Vec<String>,
    ),
    /// The file takes the placement its own module's rules name.
    ByItsOwnRules,
}

/// The answer of listing one source folder's files and path declarations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReadSourceFiles = { files: SourceFile[]; declarations: Map<string, string> };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReadSourceFilesAnswer {
    /// The folder's Rust files in the walk's order.
    pub files: Vec<SourceFile>,
    /// The last declaring file of each `#[path]` name.
    pub declarations: std::collections::BTreeMap<String, String>,
}

/// A caller's own order for a sidecar's subject.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheCallersOrderForASubject = (subject: SourceFile) => { row?: PlacementRowAnswer };
/// ```
pub type TheCallersOrderForASubject<'a> =
    dyn Fn(&SourceFile) -> Option<PlacementRowAnswer> + 'a;

/// The reading of one file's row handed to the subject-sidecar reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheSubjectFilesRow = (step: { file: SourceFile; own?: TheFolderAFileStandsIn; chain?: Set<string> }) => OneFilesPlacement;
/// ```
pub type TheSubjectFilesRow<'a> = dyn Fn(
        &SourceFile,
        Option<&TheFolderAFileStandsIn>,
        Option<&std::collections::BTreeSet<String>>,
    ) -> Result<OneFilesPlacement, PlacementDataError>
    + 'a;

/// The shared inputs of the row rules for one folder walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlacementInputs = { data: PlacementData; decided: Map<string, PlacementRow>; group?: TheGroupOfEachTargetFolder; programCrate: string; sourceFolder: string };
/// ```
#[derive(Clone, Copy)]
pub struct PlacementInputs<'a> {
    /// The planning data.
    pub data: &'a PlacementData,
    /// Every decided row keyed by the path its round wrote.
    pub decided: &'a BTreeMap<String, PlacementRow>,
    /// The group record,
    /// when the caller holds one.
    pub group: Option<&'a TheGroupOfEachTargetFolder>,
    /// The program crate's name.
    pub program_crate: &'a str,
    /// The source root's path under `src`.
    pub source_folder: &'a str,
}

/// What the planning data could not answer,
/// which no retry mends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PlacementDataError extends Error {}
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacementDataError {
    /// The refusal sentence naming the data file and shape.
    message: String,
}

/// Helpers on the data refusal.
impl PlacementDataError {
    /// Build a refusal sentence from its text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new PlacementDataError(message);
    /// ```
    pub fn new(message: impl Into<String>) -> Self {
        // The owned sentence kept for Display and fixture comparison.
        let owned: String = message.into();
        return Self {
            message: owned,
        };
    }

    /// The TypeScript error class name this error stands for.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const name = 'PlacementDataError';
    /// ```
    pub fn name(&self) -> &'static str {
        return "PlacementDataError";
    }

    /// The refusal sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message
    /// ```
    pub fn message(&self) -> &str {
        return self.message.as_str();
    }
}

/// Render the refusal as its exact diagnostic sentence.
impl fmt::Display for PlacementDataError {
    /// Write the stored sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// `${message}`
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return write!(formatter, "{}", self.message);
    }
}

/// The standard error trait for the data refusal.
impl std::error::Error for PlacementDataError {}
