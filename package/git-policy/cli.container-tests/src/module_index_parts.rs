//! What:
//!  The marker,
//!  the reasons and the shapes one old folder index is read into and its target folders' indexes are written from.
//! Why:
//!  The index splitter and the fixture tests share one typed contract for accepted,
//!  refused and reported lines.
//!  Captured from `package/git-policy/cli/bin/native-one-index-per-target-folder-parts.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { MARKER_LINES, MARKER_WORDS, type OneIndexPerTargetFolderAnswer } from './native-one-index-per-target-folder-parts.ts';
//! ```

/// Import serialization traits for fixture reference records.
use serde::{
    Deserialize,
    Serialize,
};
/// Import ordered maps for placements and preambles.
use std::collections::BTreeMap;

/// The linter's marker above an index's file list,
/// written as the two lines every index of this crate writes.
pub const MARKER_LINES: &[&str] = &[
    "//! Files in this folder,",
    "//! each using only files listed before it:",
];

/// The marker's words,
/// as the linter compares them:
/// one paragraph's words joined with single spaces.
pub const MARKER_WORDS: &str = "Files in this folder, each using only files listed before it:";

/// The words that open the pseudocode fence an index's top doc ends with,
/// with the plain apostrophe.
pub const FENCE_OPENING: &str = "In TS you'd write (pseudocode):";

/// The same words with the typographic apostrophe that several old indexes of this crate write.
pub const FENCE_OPENING_TYPOGRAPHIC: &str = "In TS you’d write (pseudocode):";

/// One paragraph of the old top doc:
/// a run of `//!` lines with no blank `//!` line inside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Paragraph = { start: number; end: number };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Paragraph {
    /// The paragraph's first line,
    /// counting the file's first line as 0.
    pub start: isize,
    /// The line after the paragraph's last line.
    pub end: isize,
}

/// No paragraph,
/// which a `start` of -1 stands for,
/// because no line of a file has that number.
pub const NO_PARAGRAPH: Paragraph = Paragraph {
    start: -1,
    end: -1,
};

/// Where the file one `mod` line declares goes after the move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DeclaredModulePlacement = { targetFolder: string; targetModule: string; modulePath?: string; aFolderOfItsOwn?: boolean };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeclaredModulePlacement {
    /// The target folder's name under the crate's `src`.
    pub target_folder: String,
    /// The module name the declared file takes after the move,
    /// without `.rs`.
    pub target_module: String,
    /// The segments that name the module's target folder after the move,
    /// joined by `::`.
    #[serde(default)]
    pub module_path: Option<String>,
    /// Whether the name a `mod` line declares is a folder of the old index's own folder.
    #[serde(default)]
    pub a_folder_of_its_own: bool,
}

/// Everything this reading is given about one old index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OneIndexPerTargetFolderOptions = { text: string; folder: string; placements: ReadonlyMap<string, DeclaredModulePlacement>; preambles: ReadonlyMap<string, readonly string[]> };
/// ```
pub struct OneIndexPerTargetFolderOptions<'text> {
    /// The old index's whole text.
    pub text: &'text str,
    /// The old index's folder,
    /// as its path under `src/`.
    pub folder: &'text str,
    /// The placement of every module the index names,
    /// keyed by the name the index looks up.
    pub placements: &'text BTreeMap<String, DeclaredModulePlacement>,
    /// Each target folder's own top-doc lines,
    /// keyed by the target folder's name.
    pub preambles: &'text BTreeMap<String, Vec<String>>,
}

/// Why one line of an old index is no line a new index can hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnsplitReason = 'code in the index' | 'names no placed module' | 'cannot be read';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UnsplitReason {
    /// An item the linter's index-only rule does not allow.
    #[serde(rename = "code in the index")]
    CodeInTheIndex,
    /// A `mod` line,
    /// `use` item or list entry whose module or file the placement does not name.
    #[serde(rename = "names no placed module")]
    NamesNoPlacedModule,
    /// A line this reading cannot parse.
    #[serde(rename = "cannot be read")]
    CannotBeRead,
}

/// One item of the old index that no new index can hold,
/// with every line it took.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnsplitLine = { line: number; text: string; block: readonly string[]; reason: UnsplitReason; message: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnsplitLine {
    /// The item's first line's number in the old index,
    /// counting the file's first line as 1.
    pub line: usize,
    /// The item's whole text,
    /// one line per line with no trailing newline.
    pub text: String,
    /// Every comment,
    /// doc and attribute line that stood above the refused line.
    pub block: Vec<String>,
    /// Why no new index can hold it.
    pub reason: UnsplitReason,
    /// The finding as one sentence naming the folder,
    /// the line,
    /// its text and the reason.
    pub message: String,
}

/// Which of the two states a reported target folder is in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReportedBecause = 'no preamble' | 'receives no declared module';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReportedBecause {
    /// The caller handed the receiving target folder no sentence for its top doc.
    #[serde(rename = "no preamble")]
    NoPreamble,
    /// The target folder receives no module the old index declares.
    #[serde(rename = "receives no declared module")]
    ReceivesNoDeclaredModule,
}

/// What one target folder of the old index did or did not receive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReportedTargetFolder = { targetFolder: string; because: ReportedBecause; message: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportedTargetFolder {
    /// The target folder's name under the crate's `src`.
    pub target_folder: String,
    /// Which of the two states the report is about.
    pub because: ReportedBecause,
    /// The report as one sentence naming the old folder and the target folder.
    pub message: String,
}

/// One target folder's new index,
/// as text and as what a caller counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TargetFolderIndex = { targetFolder: string; text: string; entries: number; lines: number; reexportedNames: readonly string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetFolderIndex {
    /// The target folder's name under the crate's `src`.
    pub target_folder: String,
    /// The new index's whole text,
    /// ending with one newline.
    pub text: String,
    /// How many list entries the new index carries.
    pub entries: usize,
    /// How many lines the new index's text holds,
    /// the last one included.
    pub lines: usize,
    /// Every name a carried `use` item re-exports here,
    /// an alias where the item renames the name.
    pub reexported_names: Vec<String>,
}

/// Everything one old index became.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OneIndexPerTargetFolderAnswer = { indexes: readonly TargetFolderIndex[]; unsplit: readonly UnsplitLine[]; reportedTargetFolders: readonly ReportedTargetFolder[]; oldParagraph: string; oldNoteAfterTheList: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OneIndexPerTargetFolderAnswer {
    /// One index for each target folder that receives material,
    /// in code unit order by the folder's name.
    pub indexes: Vec<TargetFolderIndex>,
    /// Every line of the old index no new index can hold,
    /// in the old index's line order.
    pub unsplit: Vec<UnsplitLine>,
    /// Every target folder the reading reports,
    /// in code unit order by the folder's name.
    pub reported_target_folders: Vec<ReportedTargetFolder>,
    /// The old index's `What:`/`Why:` paragraph,
    /// every line whole and unchanged.
    pub old_paragraph: String,
    /// The rest of the old top doc that no new index carries,
    /// whole and unchanged.
    pub old_note_after_the_list: String,
}

/// One entry of the old top doc's file list,
/// with its continuation lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OldEntry = { line: number; lines: readonly string[]; file?: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OldEntry {
    /// The entry's line number in the old index,
    /// counting its first line as 1.
    pub line: usize,
    /// The entry's line and every indented line under it,
    /// unchanged.
    pub lines: Vec<String>,
    /// The file name between the entry's backticks,
    /// absent when it writes none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
}

/// One item of the old index's body that a target folder's index could carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OldItem = { kind: 'mod'; line: number; declaration: string; block: readonly string[]; name: string } | { kind: 'use'; line: number; block: readonly string[]; lines: readonly string[]; module: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum OldItem {
    /// One `mod` line of the old index,
    /// with every comment and attribute line above it.
    Mod {
        /// The declaration's line number in the old index,
        /// counting its first line as 1.
        line: usize,
        /// The declaration as the old index writes it,
        /// one line.
        declaration: String,
        /// Every comment,
        /// doc and attribute line above the declaration,
        /// in order,
        /// unchanged.
        block: Vec<String>,
        /// The module name the declaration gives.
        name: String,
    },
    /// One `use` item of the old index,
    /// with every comment and attribute line above it.
    Use {
        /// The item's first line number in the old index,
        /// counting its first line as 1.
        line: usize,
        /// Every comment,
        /// doc and attribute line above the item,
        /// in order,
        /// unchanged.
        block: Vec<String>,
        /// Every line of the item itself,
        /// its first included,
        /// over as many lines as the item takes.
        lines: Vec<String>,
        /// The module the item names first,
        /// which is the name right after `use`.
        module: String,
    },
}

/// One item of the old index this reading refuses,
/// before the folder and the reason are put into its sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LineFinding = { line: number; text: string; block: readonly string[]; reason: UnsplitReason };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineFinding {
    /// The item's first line's number in the old index,
    /// counting the file's first line as 1.
    pub line: usize,
    /// The item's whole text,
    /// one line per line as the old index writes it.
    pub text: String,
    /// Every comment,
    /// doc and attribute line that stood above this line,
    /// unchanged.
    pub block: Vec<String>,
    /// Why no new index can hold it.
    pub reason: UnsplitReason,
}

/// One old index read into the parts a new index is built from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ParsedOldIndex = { paragraph: readonly string[]; noteAfterTheList: readonly string[]; fence: readonly string[]; entries: readonly OldEntry[]; items: readonly OldItem[]; findings: readonly LineFinding[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedOldIndex {
    /// The top-doc lines before the marker paragraph,
    /// unchanged,
    /// with no trailing blank `//!` line.
    pub paragraph: Vec<String>,
    /// The top-doc lines after the list and before the fence,
    /// unchanged,
    /// with no blank line at either end.
    pub note_after_the_list: Vec<String>,
    /// The fence paragraph's lines,
    /// unchanged,
    /// or nothing when the top doc holds none.
    pub fence: Vec<String>,
    /// The list's entries in the order the old top doc writes them.
    pub entries: Vec<OldEntry>,
    /// The body's carried items in the old order.
    pub items: Vec<OldItem>,
    /// Every line this reading refuses,
    /// in line order.
    pub findings: Vec<LineFinding>,
}
