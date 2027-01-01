//! What:
//!  The narrow records and refusal type the source-move visibility helpers answer with.
//! Why:
//!  The TypeScript module shapes are recorded in camelCase fixtures and read in snake_case Rust code,
//!  while the wider move report belongs to the shared source-move model.
//!  Captured from `package/git-policy/cli/bin/native-source-folder-move-types.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // type Widened = { file: string; line: number; item: string; usedBy: string; folder: string };
//! ```

/// Import serde derive support for the camelCase wire records.
use serde::Deserialize;
/// Import serde serialization for fixture comparison output.
use serde::Serialize;
/// Import sorted collections for link inputs.
use std::collections::BTreeMap;
/// Import display formatting for a refusal sentence.
use std::fmt;
/// Import path types for the injected crate root.
use std::path::Path;

/// One file placement as the visibility helpers read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FilePlacement = { source: string; target: string; targetFolder: string; modulePath: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VisibilityPlacement {
    /// The source path under the crate's root's `src/`.
    pub source: String,
    /// The target path under `src/`.
    #[serde(default)]
    pub target: String,
    /// The target folder's own name.
    pub target_folder: String,
    /// The `crate::` path segment of the target folder.
    #[serde(default)]
    pub module_path: String,
}

/// One narrow item a source file declares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NarrowItem = { line: number; item: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NarrowItem {
    /// The one-based line the declaration stands on.
    pub line: usize,
    /// The item's own name.
    pub item: String,
}

/// One restricted field of a type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RestrictedField = { line: number; field: string; type: string; typeVisibility: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestrictedField {
    /// The one-based line the field stands on.
    pub line: usize,
    /// The field's own name.
    pub field: String,
    /// The type the field belongs to.
    #[serde(rename = "type")]
    pub type_name: String,
    /// The visibility the type stands with.
    #[serde(default)]
    pub type_visibility: String,
}

/// One item a move widens with the user that proves it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Widened = { file: string; line: number; item: string; usedBy: string; folder: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WidenedItem {
    /// The declaring file's path under the crate's root.
    pub file: String,
    /// The one-based line the declaration stands on.
    pub line: usize,
    /// The item's name.
    pub item: String,
    /// The user's path under the crate's root.
    pub used_by: String,
    /// The folder the user stands in after the move.
    pub folder: String,
}

/// One field a move widens with its type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WidenedField = { file: string; line: number; type: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WidenedField {
    /// The declaring file's path under the crate's root.
    pub file: String,
    /// The one-based line the field stands on.
    pub line: usize,
    /// The type the field belongs to.
    #[serde(rename = "type")]
    pub type_name: String,
}

/// The counted summary a dry run prints beside a move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WideningSummary = { lines: number; outsideTests: number; fields: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WideningSummary {
    /// How many items were widened.
    pub lines: usize,
    /// How many widened items stand outside test-only files.
    pub outside_tests: usize,
    /// How many fields were widened.
    pub fields: usize,
}

/// One file's widened text with each proof and field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WidenedText = { text: string; widened: Widened[]; fields: WidenedField[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WidenedText {
    /// The text with proved declarations widened.
    pub text: String,
    /// Each item the text widened.
    pub widened: Vec<WidenedItem>,
    /// Each field the text widened.
    pub fields: Vec<WidenedField>,
}

/// Every widening read from a crate tree and explicit maps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WideningsAnswer = { widened: Widened[]; fields: WidenedField[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WideningsAnswer {
    /// Each item the move widens.
    pub widened: Vec<WidenedItem>,
    /// Each field the move widens.
    pub fields: Vec<WidenedField>,
}

/// Every widening with the summary a dry run prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WideningOfMoveAnswer = { widened: Widened[]; widenedFields: WidenedField[]; widening: WideningSummary };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WideningOfMoveAnswer {
    /// Each item the move widens.
    pub widened: Vec<WidenedItem>,
    /// Each field the move widens.
    pub widened_fields: Vec<WidenedField>,
    /// The counts the dry run prints.
    pub widening: WideningSummary,
}

/// One path a move renames.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MovedPath = { from: string; to: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovedPath {
    /// The old path under the crate's root.
    pub from: String,
    /// The new path under the crate's root.
    pub to: String,
}

/// One link a move writes where no link stood.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MadeLink = { path: string; to: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MadeLink {
    /// The new link path under the crate's root.
    pub path: String,
    /// The relative target the link spells.
    pub to: String,
}

/// What a move does with the links of a folder and its users.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LinkMovesAnswer = { links: MovedPath[]; made: MadeLink[]; removed: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkMovesAnswer {
    /// Links the move renames.
    pub links: Vec<MovedPath>,
    /// Links the move writes where none stood.
    pub made: Vec<MadeLink>,
    /// Links the move removes.
    pub removed: Vec<String>,
}

/// The files a folder keeps when only some files leave.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheFilesLeaving = { sources: string[]; theFolderGoes: boolean };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LeavingFilesInput {
    /// Each file that leaves,
    /// as its path under `src/`.
    #[serde(default)]
    pub sources: Vec<String>,
    /// Whether every file of the folder leaves.
    #[serde(default)]
    pub the_folder_goes: bool,
}

/// The inputs one move's link planning reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LinkMovesInput = { crateRoot: Path; sourceFolder: string; oldFolder: string; placements: FilePlacement[]; newSourceText: Map<string, string>; sourceRoot: string; folderPaths: Map<string, string>; modulePaths: Map<string, string>; levelTake: boolean; leaving?: TheFilesLeaving };
/// ```
pub struct LinkMovesInput<'a> {
    /// The crate's root.
    pub crate_root: &'a Path,
    /// The source folder's path under `src/`.
    pub source_folder: &'a str,
    /// The old folder's own name.
    pub old_folder: &'a str,
    /// Every placed file,
    /// with the rule that placed it.
    pub placements: &'a [VisibilityPlacement],
    /// Every source file's text after the move,
    /// keyed by the path it stood at.
    pub new_source_text: &'a BTreeMap<String, String>,
    /// The crate's source root under `src/`.
    pub source_root: &'a str,
    /// The path each target folder has after the move.
    pub folder_paths: &'a BTreeMap<String, String>,
    /// The segments each target folder is named by after the move.
    pub module_paths: &'a BTreeMap<String, String>,
    /// Whether this move also takes the source root's own level.
    pub level_take: bool,
    /// The files the folder keeps,
    /// when only some files leave.
    pub leaving: Option<&'a LeavingFilesInput>,
}

/// One retired index whose declared children the move reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RetiredIndexTopDoc = { source: string; folder: string; children: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RetiredIndexReference {
    /// The retired index's path under `src/`.
    pub source: String,
    /// The folder the index stood in.
    pub folder: String,
    /// The child folders its `mod` lines declared.
    #[serde(default)]
    pub children: Vec<String>,
}

/// The placement answer parts a refusal reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlacementAnswerInput = { placements: FilePlacement[]; retiredIndexTopDocs: RetiredIndexTopDoc[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlacementAnswerInput {
    /// Every placement the move writes.
    pub placements: Vec<VisibilityPlacement>,
    /// Every retired index the split left.
    #[serde(default)]
    pub retired_index_top_docs: Vec<RetiredIndexReference>,
}

/// A refusal carrying the TypeScript error class name and sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SourceFolderMoveRefusalError extends Error { name = 'SourceFolderMoveRefusalError' }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceMoveVisibilityError {
    /// The TypeScript error class name.
    name: &'static str,
    /// The refusal sentence.
    message: String,
}

/// Helpers that build and read a visibility refusal.
impl SourceMoveVisibilityError {
    /// Build the source-move refusal error with its TypeScript class name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new SourceFolderMoveRefusalError(message);
    /// ```
    pub fn refusal(message: String) -> Self {
        return Self {
            name: "SourceFolderMoveRefusalError",
            message,
        };
    }

    /// Build the gate path error with its TypeScript class name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new NativeGateError(message);
    /// ```
    pub fn gate(message: String) -> Self {
        return Self {
            name: "NativeGateError",
            message,
        };
    }

    /// The TypeScript error class name this error stands for.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name
    /// ```
    pub fn name(&self) -> &'static str {
        return self.name;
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

/// Render a refusal as its sentence.
impl fmt::Display for SourceMoveVisibilityError {
    /// Write the carried sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// String(error)
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return write!(formatter, "{}", self.message);
    }
}

/// Mark the refusal as a standard error with its own message.
impl std::error::Error for SourceMoveVisibilityError {}
