//! What:
//!  The narrow records,
//!  sentinels and refusal type the source-move index planning group reads and answers.
//! Why:
//!  The file-list,
//!  shelf,
//!  crate-root,
//!  published-name,
//!  re-export and per-folder index planners pass these records between each other,
//!  while the shared move model owns the top-level move report.
//!  Captured from `package/git-policy/cli/bin/native-source-folder-move-types.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import type { IndexReport, PathRewrite, TargetBlock, TargetFolderFile } from './native-source-folder-move-types.ts';
//! ```

/// Import the shared placement-data refusal.
use crate::source_placement::PlacementDataError;
/// Import serialization and deserialization support for fixture-checked records.
use serde::{
    Deserialize,
    Serialize,
};
/// Import formatting for refusal messages.
use std::fmt;

/// The characters one `///` line may carry between its marker and its end.
pub const DOC_LINE_TEXT_LIMIT: usize = 116;

/// The page that keeps the top docs of folder indexes a move replaced,
/// under the crate's root.
pub const OLD_TOP_DOCS_PAGE: &str = "doc/the-top-docs-of-the-folder-indexes-the-move-replaced.md";

/// The marker every line of an index's top doc opens with.
pub const DOC_MARKER: &str = "//!";

/// The fewest spaces that stand between a list entry and an indented line under it.
pub const INDENTED_DOC_SPACES: usize = 3;

/// The characters a sentence's trailing punctuation and spaces are taken from.
pub const PUNCTUATION_AND_SPACES: &str = " \t\n\r\x0C\x0B.,;:";

/// The opening of one list entry line of an index's top doc.
pub const ENTRY_OPENING: &str = "//! - `";

/// The words that open the marker block above an index's file list.
pub const LIST_MARKER_OPENING: &str = "Files in this folder,";

/// The words that end the marker block above an index's file list.
pub const LIST_MARKER_WORDS: &str = "each using only files listed before it:";

/// The sentence a crate root gives a library folder when the group record has no shelf sentence.
pub const LIBRARY_SENTENCE_PREFIX: &str = "The folders of the library '";

/// The words that end the library fallback sentence.
pub const LIBRARY_SENTENCE_SUFFIX: &str = "', which the split lifts later.";

/// The suffix that marks a target folder's index file.
pub const INDEX_FILE_SUFFIX: &str = "/mod.rs";

/// The source-root prefix every crate path omits.
pub const SOURCE_PREFIX: &str = "src/";

/// The suffix of the published-name list file.
pub const ITEM_LIST_FILE_NAME: &str = "items_nameable_from_outside_release.txt";

/// The folder under the source root that holds the published-name list.
pub const SOURCE_GUARD_FOLDER: &str = "source_guard";

/// What the source-move index group refuses,
/// which no retry mends.
#[derive(Debug)]
pub enum SourceMoveIndexError {
    /// A refusal matching TypeScript's `SourceFolderMoveRefusalError`.
    Refusal(
        /// The refusal sentence naming the index line or folder that cannot be rewritten,
        /// printed as the whole answer.
        String,
    ),
    /// An operating-system read or stat failure.
    Io(
        /// The operating system's own error from a failed read or stat,
        /// passed on so its kind and message reach the caller.
        std::io::Error,
    ),
    /// A shared placement-data refusal.
    PlacementData(
        /// The placement-data refusal with its own class name and sentence,
        /// passed on unchanged rather than rebuilt as an index refusal.
        PlacementDataError,
    ),
    /// A path-kind failure matching TypeScript's `NativeGateError`.
    Gate(
        /// The failure sentence the gate's error class carries,
        /// reported as the native gate failure's message.
        String,
    ),
}

/// Helpers on the source-move index refusal.
impl SourceMoveIndexError {
    /// The error class name the TypeScript refusal carries.
    pub fn name(&self) -> &'static str {
        return match self {
            SourceMoveIndexError::Refusal(_) => "SourceFolderMoveRefusalError",
            SourceMoveIndexError::Io(_) => "Error",
            SourceMoveIndexError::PlacementData(_) => "PlacementDataError",
            SourceMoveIndexError::Gate(_) => "NativeGateError",
        };
    }

    /// The refusal sentence.
    pub fn message(&self) -> String {
        return match self {
            SourceMoveIndexError::Refusal(text) => text.clone(),
            SourceMoveIndexError::Io(error) => error.to_string(),
            SourceMoveIndexError::PlacementData(error) => error.message().to_string(),
            SourceMoveIndexError::Gate(text) => text.clone(),
        };
    }
}

/// Convert an operating-system failure into the shared refusal.
impl From<std::io::Error> for SourceMoveIndexError {
    /// Wrap the operating-system error unchanged.
    fn from(error: std::io::Error) -> Self {
        return Self::Io(error);
    }
}

/// Render the refusal as its exact diagnostic sentence.
impl fmt::Display for SourceMoveIndexError {
    /// Write the stored refusal sentence.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return write!(formatter, "{}", self.message());
    }
}

/// The standard error trait for the source-move index refusal.
impl std::error::Error for SourceMoveIndexError {}

/// One file of a target folder after the move:
/// its name,
/// module and rewritten text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TargetFolderFile {
    /// The file's own name,
    /// as the folder's list spells it.
    pub name: String,
    /// The module the file declares after the move.
    pub module: String,
    /// The file's text after the move.
    pub text: String,
}

/// One file row of a target folder's block in the target-tree page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TargetBlockFile {
    /// The file's own name.
    pub name: String,
    /// The sentence the block gives the file.
    pub sentence: String,
}

/// One target folder's block in the target-tree page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetBlock {
    /// The folder's job sentence,
    /// when the block writes one.
    #[serde(default)]
    pub job_sentence: Option<String>,
    /// The folders the block's `uses/` row names,
    /// when the block has one.
    #[serde(default)]
    pub uses_row: Option<Vec<String>>,
    /// The files the block lists,
    /// in the block's order.
    #[serde(default)]
    pub files: Vec<TargetBlockFile>,
}

/// What one target folder's index carries,
/// and the order the block and the index give.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexReport {
    /// The index file,
    /// under the crate's root.
    pub path: String,
    /// The files the target tree's block lists,
    /// in the block's order.
    pub block_order: Vec<String>,
    /// The files the index lists,
    /// in the order it lists them.
    pub written_order: Vec<String>,
    /// Whether the move wrote the file list.
    pub wrote_list: bool,
    /// The folder's job sentence,
    /// when the block gives one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub job_sentence: Option<String>,
    /// The block's `uses/` row,
    /// when the block has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uses_row: Option<Vec<String>>,
}

/// One textual rewrite of a path that names a moved file or folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PathRewrite {
    /// The old path as a line writes it.
    pub from: String,
    /// The new path it stands for.
    pub to: String,
    /// Whether the old path is a folder's own path,
    /// which stands only where the path ends.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub a_whole_path: Option<bool>,
    /// Whether the new path is every target folder the folder's files stand in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub a_list_of_every_target_folder: Option<bool>,
}

/// The files of one folder a move takes some of away,
/// with the fields the index planners read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LeavingFiles {
    /// The folder the files leave,
    /// as its path under `src/`.
    pub folder: String,
    /// The folder's own name.
    pub folder_name: String,
    /// Each file that leaves,
    /// as its path under `src/`.
    pub sources: Vec<String>,
    /// Each module that leaves.
    pub modules: Vec<String>,
    /// Whether the folder itself goes.
    pub the_folder_goes: bool,
}

/// The published-name list's new text and what the move renamed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlannedItemList {
    /// The list's path under the crate's root,
    /// after the move.
    pub path: String,
    /// The list's whole text after the move.
    pub text: String,
    /// How many lines the list held before its final newline.
    pub lines: usize,
    /// How many keys the move renamed.
    pub renamed: usize,
}

/// The page one move appends the replaced indexes' top docs to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OldTopDocsPage {
    /// The page's path under the crate's root.
    pub path: String,
    /// The page's whole text,
    /// with this move's records appended.
    pub text: String,
    /// How many records this move appended.
    pub paragraphs: usize,
}

/// The answer of the replaced-top-docs planner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OldTopDocsAnswer {
    /// The move replaced no index,
    /// so no page records one.
    NoPage,
    /// The page and the records it gained.
    Page(
        /// The old top-docs page with its path,
        /// text and paragraph count,
        /// which the move appends to.
        OldTopDocsPage,
    ),
}

/// The answer of rewriting the planning data's single-item rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ItemRowsAnswer {
    /// No row named a module this move renames.
    NoRowNamedARenamedModule,
    /// The data's new text.
    Text(
        /// The planning data file's whole new text once one or more rows were rewritten.
        String,
    ),
}

/// One target folder's index and the indexes its merge replaced.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OneTargetsIndex {
    /// What the folder's index carries.
    pub report: IndexReport,
    /// The text the move writes at the index's path,
    /// when it changes it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Each index this merge replaced.
    pub merged: Vec<crate::source_placement::SplitIndexPlacement>,
}

/// The one-target index planner's answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OneTargetsIndexAnswer {
    /// The move lands no index in the target folder.
    NoIndexForThisFolder,
    /// The target folder's index.
    Index(
        /// The folder's index with its report,
        /// its new text when the move changes it and each index the merge replaced.
        OneTargetsIndex,
    ),
}

/// The indexes written while some files leave a standing folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TheIndexesAnswer {
    /// One report for each target folder's index,
    /// in the order the folders are read.
    pub reports: Vec<IndexReport>,
    /// Each written index's path and text,
    /// in insertion order.
    pub texts: Vec<(String, String)>,
}

/// What planning every target folder's index answered.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlannedIndexes {
    /// Each target folder's report.
    pub reports: Vec<IndexReport>,
    /// The index text written for each target folder,
    /// keyed by the index's path under the crate's root.
    pub texts: Vec<(String, String)>,
    /// Each one-folder index merged into a standing index.
    pub merged: Vec<crate::source_placement::SplitIndexPlacement>,
}
