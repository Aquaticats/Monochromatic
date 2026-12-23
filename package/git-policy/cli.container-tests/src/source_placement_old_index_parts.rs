//! What:
//!  The marker,
//!  reason,
//!  parsing and writing shapes of an old source-folder index.
//! Why:
//!  The placement cycle splits an old index into one index per target folder,
//!  and each refused line and reported folder keeps the fields its sentence names.
//!  Captured from `native-one-index-per-target-folder-parts.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import type { ParsedOldIndex, OneIndexPerTargetFolderAnswer } from './native-one-index-per-target-folder-parts.ts';
//! ```

/// Import serialization for the direct split fixtures.
use serde::Serialize;

/// The linter's marker lines above an index's file list.
pub const MARKER_LINES: [&str; 2] = [
    "//! Files in this folder,",
    "//! each using only files listed before it:",
];

/// The marker's words with single spaces,
/// as the linter compares them.
pub const MARKER_WORDS: &str =
    "Files in this folder, each using only files listed before it:";

/// The fence opening with a plain apostrophe.
pub const FENCE_OPENING: &str = "In TS you'd write (pseudocode):";

/// The fence opening with the typographic apostrophe.
pub const FENCE_OPENING_TYPOGRAPHIC: &str = "In TS you’d write (pseudocode):";

/// Where the file one `mod` line declares goes after the move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DeclaredModulePlacement = { targetFolder: string; targetModule: string; modulePath?: string; aFolderOfItsOwn?: boolean };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclaredModulePlacement {
    /// The target folder's name under `src`.
    pub target_folder: String,
    /// The module name the declared file takes after the move.
    pub target_module: String,
    /// The segments naming the target folder in a crate path.
    pub module_path: Option<String>,
    /// Whether the name declares a child folder rather than a file beside the index.
    pub a_folder_of_its_own: bool,
}

/// Why one line of an old index cannot be held by a new index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnsplitReason = 'code in the index' | 'names no placed module' | 'cannot be read';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum UnsplitReason {
    /// The line is code an index may not hold.
    #[serde(rename = "code in the index")]
    CodeInTheIndex,
    /// The line names no placed module.
    #[serde(rename = "names no placed module")]
    NamesNoPlacedModule,
    /// The reading cannot parse the line.
    #[serde(rename = "cannot be read")]
    CannotBeRead,
}

/// One item of an old index that no new index can hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnsplitLine = { line: number; text: string; block: string[]; reason: UnsplitReason; message: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UnsplitLine {
    /// The item's first line number,
    /// counting the file's first line as 1.
    pub line: usize,
    /// The item's whole text.
    pub text: String,
    /// Every comment,
    /// doc and attribute line above the item.
    pub block: Vec<String>,
    /// Why no new index can hold the item.
    pub reason: UnsplitReason,
    /// The finding as one sentence naming folder,
    /// line,
    /// text and reason.
    pub message: String,
}

/// What one target folder of the old index did or did not receive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReportedTargetFolder = { targetFolder: string; because: 'no preamble' | 'receives no declared module'; message: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportedTargetFolder {
    /// The target folder's name under `src`.
    pub target_folder: String,
    /// Whether no preamble or no carried module caused the report.
    pub because: String,
    /// The report as one sentence.
    pub message: String,
}

/// One target folder's new index text and counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TargetFolderIndex = { targetFolder: string; text: string; entries: number; lines: number; reexportedNames: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetFolderIndex {
    /// The target folder's name under `src`.
    pub target_folder: String,
    /// The new index's whole text ending with one newline.
    pub text: String,
    /// How many list entries the index carries.
    pub entries: usize,
    /// How many lines the index's text holds.
    pub lines: usize,
    /// Every name a carried `use` item re-exports here.
    pub reexported_names: Vec<String>,
}

/// Everything one old index became.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OneIndexPerTargetFolderAnswer = { indexes: TargetFolderIndex[]; unsplit: UnsplitLine[]; reportedTargetFolders: ReportedTargetFolder[]; oldParagraph: string; oldNoteAfterTheList: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OneIndexPerTargetFolderAnswer {
    /// One index for each target folder that receives material.
    pub indexes: Vec<TargetFolderIndex>,
    /// Every line the reading cannot split,
    /// in line order.
    pub unsplit: Vec<UnsplitLine>,
    /// Every target folder the reading reports,
    /// in code unit order.
    pub reported_target_folders: Vec<ReportedTargetFolder>,
    /// The old index's `What:`/`Why:` paragraph.
    pub old_paragraph: String,
    /// The rest of the old top doc after its list.
    pub old_note_after_the_list: String,
}

/// One paragraph's start and end line numbers in an old index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Paragraph = { start: number; end: number };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Paragraph {
    /// The zero-based index of the paragraph's first line in the old index,
    /// or `usize::MAX` when the run holds no paragraph at all.
    pub start: usize,
    /// The index of the blank doc line or fence that ended the paragraph,
    /// so a caller scanning the paragraph stops before it.
    pub end: usize,
}

/// No paragraph stands at this one,
/// which a start of usize::MAX marks.
pub const NO_PARAGRAPH: Paragraph = Paragraph {
    start: usize::MAX,
    end: usize::MAX,
};

/// One `mod` line of the old index with its comment block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OldModItem = { kind: 'mod'; line: number; declaration: string; block: string[]; name: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OldModItem {
    /// The declaration's line number,
    /// counting the first line as 1.
    pub line: usize,
    /// The declaration as the old index writes it.
    pub declaration: String,
    /// Comment,
    /// doc and attribute lines directly above it.
    pub block: Vec<String>,
    /// The module name the declaration gives.
    pub name: String,
}

/// One `use` item of the old index with its comment block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OldUseItem = { kind: 'use'; line: number; block: string[]; lines: string[]; module: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OldUseItem {
    /// The item's first line number.
    pub line: usize,
    /// Comment,
    /// doc and attribute lines directly above it.
    pub block: Vec<String>,
    /// Every line of the item itself.
    pub lines: Vec<String>,
    /// The module the item names first.
    pub module: String,
}

/// One item of an old index's body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OldItem = OldModItem | OldUseItem;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OldItem {
    /// A carried `mod` declaration.
    Mod(
        /// The declaration line,
        /// the block above it and the module name it gives.
        OldModItem,
    ),
    /// A carried `use` item.
    Use(
        /// The item's lines,
        /// the block above it and the module it names first.
        OldUseItem,
    ),
}

/// One entry of the old top doc's file list with continuation lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OldEntry = { line: number; lines: string[]; file?: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OldEntry {
    /// The entry's line number.
    pub line: usize,
    /// The entry's line and every indented continuation line.
    pub lines: Vec<String>,
    /// The file name between the entry's backticks,
    /// when written.
    pub file: Option<String>,
}

/// One refused item before its folder and reason are put into its sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LineFinding = { line: number; text: string; block: string[]; reason: UnsplitReason };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineFinding {
    /// The item's first line number.
    pub line: usize,
    /// The item's whole text.
    pub text: String,
    /// Comment,
    /// doc and attribute lines above the item.
    pub block: Vec<String>,
    /// Why the line is refused.
    pub reason: UnsplitReason,
}

/// One old index read into the parts a new index is built from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ParsedOldIndex = { paragraph: string[]; noteAfterTheList: string[]; fence: string[]; entries: OldEntry[]; items: OldItem[]; findings: LineFinding[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedOldIndex {
    /// The top-doc lines before the marker paragraph.
    pub paragraph: Vec<String>,
    /// The top-doc lines after the list and before the fence.
    pub note_after_the_list: Vec<String>,
    /// The fence paragraph's lines,
    /// or empty.
    pub fence: Vec<String>,
    /// The list's entries in the old top doc's order.
    pub entries: Vec<OldEntry>,
    /// The body's carried items in the old order.
    pub items: Vec<OldItem>,
    /// Every line this reading refuses,
    /// in line order.
    pub findings: Vec<LineFinding>,
}

/// One carried `mod` line ready for its target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CarriedMod = { targetFolder: string; order: number; lines: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CarriedMod {
    /// The target folder's name.
    pub target_folder: String,
    /// The declaration's order among the old body's items.
    pub order: usize,
    /// The block and renamed declaration lines.
    pub lines: Vec<String>,
}

/// One carried `use` item ready for its target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CarriedUse = { targetFolder: string; order: number; lines: string[]; reexportedNames: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CarriedUse {
    /// The target folder's name.
    pub target_folder: String,
    /// The item's order among the old body's items.
    pub order: usize,
    /// The block and renamed item lines.
    pub lines: Vec<String>,
    /// Every name the item re-exports in its target folder.
    pub reexported_names: Vec<String>,
}

/// One carried list entry ready for its target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CarriedEntry = { targetFolder: string; order: number; lines: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CarriedEntry {
    /// The target folder's name.
    pub target_folder: String,
    /// The entry's order among the old list's entries.
    pub order: usize,
    /// The renamed entry line and its continuation lines.
    pub lines: Vec<String>,
}
