//! What:
//!  The plan,
//!  option,
//!  block,
//!  path and undo records the source-folder mover shares.
//! Why:
//!  Placement,
//!  rewriting,
//!  reporting and undoing all read these same records,
//!  so one module fixes their field names and wire keys.
//!  Captured from `package/git-policy/cli/bin/native-source-folder-move-types.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import type { MoveOptions, PathRewrite, WritePlan } from './native-source-folder-move-types.ts';
//! ```

/// Import serialization support for the mover records.
use serde::Serialize;
/// What:
///  `Serializer` is the trait that writes one value of a type into serde's output.
///  Its sibling `Serialize` on the record says what to write rather than where to write it.
/// Why:
///  the custom serialisers below write the undo log's steps and options in the TypeScript wire shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (serializer) => serializer.serialize(plainObject);
/// ```
use serde::Serializer;
/// Import the report records a plan embeds.
use crate::source_move_model_report_records::AllowListReport;
/// What:
///  `IndexReport` is what one target folder's index carries and the orders the page gives it.
///  Its sibling `RewrittenFile` is one rewritten file rather than an index report.
/// Why:
///  a write plan embeds each target folder's index report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report: IndexReport = { path, blockOrder, writtenOrder, wroteList };
/// ```
use crate::source_move_model_report_records::IndexReport;
/// What:
///  `RewrittenFile` is one file whose text the move rewrote,
///  with its changed line numbers.
///  Its sibling `Widened` is one item a move widened instead.
/// Why:
///  a write plan lists every rewritten file it produces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const file: RewrittenFile = { path, lines };
/// ```
use crate::source_move_model_report_records::RewrittenFile;
/// What:
///  `Widened` is one item a move widens to `pub(crate)`,
///  with the user that reaches it.
///  Its sibling `WidenedField` is one widened field rather than one widened item.
/// Why:
///  a write plan lists every widened item it causes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const widened: Widened = { file, line, item, usedBy, folder };
/// ```
use crate::source_move_model_report_records::Widened;
/// What:
///  `WidenedField` is one field a move widens,
///  with the type whose visibility it takes.
///  Its sibling `Widened` is one widened item rather than one field.
/// Why:
///  a write plan lists every widened field it causes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const field: WidenedField = { file, line, type };
/// ```
use crate::source_move_model_report_records::WidenedField;
/// What:
///  `WideningSummary` is what widening added,
///  both written lines and fields.
///  Its sibling `Widened` is one widened item rather than the whole summary.
/// Why:
///  a write plan prints the widening totals from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const summary: WideningSummary = { lines, outsideTests, fields };
/// ```
use crate::source_move_model_report_records::WideningSummary;
/// Import the sentinel of an absent Git answer.
use crate::source_move_model_constants::NoGitAnswer;
/// Import placement records a plan embeds.
use crate::source_placement::SplitIndexPlacement;
/// Import sorted maps and sets for plan lookups.
use std::collections::BTreeMap;
/// What:
///  `BTreeSet` is a sorted set of names or paths the plan touches.
///  Its sibling `HashSet` would give those entries no stable order.
/// Why:
///  a write plan keeps each written path and each rewritten file once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const paths = new Set<string>();
/// ```
use std::collections::BTreeSet;

/// Share the path pair with reports without depending back on plans.
pub use crate::source_move_model_report_records::MovedPath;

/// What:
///  One textual rewrite of a path naming a moved file or folder.
/// Why:
///  Rewrites carry an optional whole-path flag and a page list flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathRewrite = { from: string; to: string; aWholePath?: boolean; aListOfEveryTargetFolder?: boolean };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PathRewrite {
    /// The old path as a line writes it.
    pub from: String,
    /// The new path it stands for.
    pub to: String,
    /// Whether the old path is a folder's own path,
    /// matched only at path end.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub a_whole_path: Option<bool>,
    /// Whether the new path lists every target folder for a reader's page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub a_list_of_every_target_folder: Option<bool>,
}

/// What:
///  One folder a move carries away and the paths its files reach after it.
/// Why:
///  A file naming the folder two ways is refused through this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CarriedFolder = { from: string; pathUnderSrc: string; to: readonly string[]; under: readonly string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CarriedFolder {
    /// The folder's own name before the move.
    pub from: String,
    /// The folder's path under the crate's `src/` before the move.
    pub path_under_src: String,
    /// Every path its files' folders stand at after the move.
    pub to: Vec<String>,
    /// Every old path the move rewrites under this folder.
    pub under: Vec<String>,
}

/// What:
///  One `uses/` link a move writes at a path where no link stood.
/// Why:
///  A move of some files leaves the source folder's links beside new links.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MadeLink = { path: string; to: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MadeLink {
    /// The link's own path under the crate's root.
    pub path: String,
    /// The folder it points at,
    /// as its path under `src/`.
    pub to: String,
}

/// What:
///  One target-folder block file row with the sentence under it.
/// Why:
///  The target tree's page gives every file row one sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TargetBlockFile = { name: string; sentence: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TargetBlockFile {
    /// The file's own name.
    pub name: String,
    /// The sentence the row carries.
    pub sentence: String,
}

/// What:
///  One target folder's block of the target tree's file-by-file page.
/// Why:
///  The mover reads the folder's job sentence,
///  its `uses/` row and its files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TargetBlock = { jobSentence?: string; usesRow?: readonly string[]; files: readonly TargetBlockFile[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetBlock {
    /// The folder's job sentence,
    /// when the block writes one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub job_sentence: Option<String>,
    /// The folders the block's `uses/` row names,
    /// when it writes one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uses_row: Option<Vec<String>>,
    /// The files the block lists in its own order.
    pub files: Vec<TargetBlockFile>,
}

/// What:
///  One file of a target folder after the move.
/// Why:
///  Index order reads the file's name,
///  module and rewritten text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TargetFolderFile = { name: string; module: string; text: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TargetFolderFile {
    /// The file's own name.
    pub name: String,
    /// The module the file declares after the move.
    pub module: String,
    /// The file's text after the move.
    pub text: String,
}

/// What:
///  What the move was told to do.
/// Why:
///  One options record carries the crate,
///  folders,
///  data files and commit words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MoveOptions = { crateRoot; repositoryRoot; sourceFolder; files?; dataPath; decidedPath; targetTreeFilesPath; dryRun; checkCommand?; message?; liftsPath?; groupPath?; besideTheCrate?; gitEnvironment? };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MoveOptions {
    /// The crate's root.
    pub crate_root: String,
    /// The repository's root,
    /// where the commit's paths are relative.
    pub repository_root: String,
    /// The source folder's path under `src/`.
    pub source_folder: String,
    /// The files the move takes out of the folder,
    /// when it takes some.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<String>>,
    /// The planning data's file.
    pub data_path: String,
    /// The folder of decided rows.
    pub decided_path: String,
    /// The target tree's file-by-file page.
    pub target_tree_files_path: String,
    /// Whether to write nothing and only report.
    pub dry_run: bool,
    /// The command to run after writing,
    /// when one is named.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_command: Option<String>,
    /// The commit message,
    /// when one is named.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// The libraries file,
    /// when the caller names one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lifts_path: Option<String>,
    /// The group record file,
    /// when the caller names one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_path: Option<String>,
    /// Folders beside the crate read for rewrites.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beside_the_crate: Option<Vec<String>>,
    /// The environment every `git` command of the move runs with.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub git_environment: Option<BTreeMap<String, String>>,
}

/// What:
///  One step of a move that a stop must undo.
/// Why:
///  Every write or rename records enough to put the tree back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UndoStep = { kind: 'rename'; from; to } | { kind: 'write'; path; before } | ...;
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum UndoStep {
    /// A file the move renamed.
    Rename {
        /// The path the file stood at.
        from: String,
        /// The path the file stands at now.
        to: String,
    },
    /// A file's text the move wrote.
    Write {
        /// The path the move wrote.
        path: String,
        /// The text the path held before the write.
        before: String,
    },
    /// A file the move created.
    WriteCreated {
        /// The path the move created.
        path: String,
    },
    /// A `uses/` link the move made under a new name.
    Link {
        /// The path the link stood at.
        from: String,
        /// The path the link stands at now.
        to: String,
        /// The folder the link pointed at before the move.
        target: String,
    },
    /// A folder the move made.
    FolderMade {
        /// The folder's path under the crate's root.
        path: String,
    },
    /// A folder the move emptied and removed.
    FolderRemoved {
        /// The folder's path under the crate's root.
        path: String,
    },
    /// A `uses/` link the move wrote where no link stood.
    LinkMade {
        /// The link's path under the crate's root.
        path: String,
    },
    /// A `uses/` link the move removed.
    LinkRemoved {
        /// The link's path under the crate's root.
        path: String,
        /// The target the link held,
        /// as the link spells it.
        target: String,
    },
}

/// What:
///  What Git answered for the index,
///  or the no-git-answer sentinel.
/// Why:
///  A stop must tell "nothing staged" apart from any string Git can print.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UndoAnswerIndex = string | typeof NO_GIT_ANSWER;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UndoAnswerIndex {
    /// The string Git answered.
    Answer(
        /// The text Git printed for the index,
        /// kept verbatim as the stop reports it.
        String,
    ),
    /// Nothing was staged,
    /// so the no-git-answer sentinel stands here.
    NoGitAnswer(
        /// The sentinel making "nothing staged" distinct from any string Git can print.
        NoGitAnswer,
    ),
}

/// Serialize a string answer directly and the sentinel as null.
impl Serialize for UndoAnswerIndex {
    /// Write the answer's wire value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// JSON.stringify(answer.index);
    /// ```
    fn serialize<S>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        return match self {
            Self::Answer(text) => serializer.serialize_str(text.as_str()),
            Self::NoGitAnswer(_sentinel) => serializer.serialize_none(),
        };
    }
}

/// What:
///  What a stop put back.
/// Why:
///  A stopped move reports every restored path and Git's index answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UndoAnswer = { paths: readonly string[]; index: string | typeof NO_GIT_ANSWER };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UndoAnswer {
    /// Every path the stop put back,
    /// in its order.
    pub paths: Vec<String>,
    /// What Git answered for the index,
    /// or the sentinel.
    pub index: UndoAnswerIndex,
}

/// The new text of the allow list and its report in a write plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlanAllowList = { path: string; text: string; report: AllowListReport };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AllowListPlan {
    /// The allow-list file's path.
    pub path: String,
    /// The allow list's new text.
    pub text: String,
    /// What the allow list did.
    pub report: AllowListReport,
}

/// The published-name list's new text and counts in a write plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WritePlanItemList = { path: string; text: string; lines: number; renamed: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WritePlanItemList {
    /// The list's path.
    pub path: String,
    /// The list's new text.
    pub text: String,
    /// The list's line count.
    pub lines: usize,
    /// How many keys the move renamed.
    pub renamed: usize,
}

/// The page keeping old top docs,
/// with its new text and paragraph count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OldTopDocsPage = { path: string; text: string; paragraphs: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OldTopDocsPage {
    /// The page's path under the crate's root.
    pub path: String,
    /// The page's new text.
    pub text: String,
    /// How many paragraphs the move appended.
    pub paragraphs: usize,
}

/// What:
///  Every text the move writes,
///  worked out before anything changes on disk.
/// Why:
///  Applying a move and stopping it both read one complete plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WritePlan = { sourceRoot; levelTake; folderPaths; moved; rewritten; texts; allowList?; itemList?; index; splitIndexes; removed; linksMade; removedLinks; widened; widenedFields; widening; oldTopDocs?; carried; rewrites; childFolders };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WritePlan {
    /// The crate's source root under `src/`.
    pub source_root: String,
    /// Whether the plan takes the source root's own level.
    pub level_take: bool,
    /// The path under `src/` each target folder has after the move.
    pub folder_paths: BTreeMap<String, String>,
    /// Every path the move renames.
    pub moved: Vec<MovedPath>,
    /// Every file outside the moved folder whose text changed.
    pub rewritten: Vec<RewrittenFile>,
    /// Every file's new text keyed by its path after the move.
    pub texts: BTreeMap<String, String>,
    /// The allow list's new text and report.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_list: Option<AllowListPlan>,
    /// The published-name list's new text and counts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item_list: Option<WritePlanItemList>,
    /// What each target folder's index carries.
    pub index: Vec<IndexReport>,
    /// Each index a source folder's index split into.
    pub split_indexes: Vec<SplitIndexPlacement>,
    /// Every path the move removes.
    pub removed: Vec<String>,
    /// Every `uses/` link the move writes where none stood.
    pub links_made: Vec<MadeLink>,
    /// Every `uses/` link the move removes.
    pub removed_links: Vec<String>,
    /// Every item the move widened.
    pub widened: Vec<Widened>,
    /// Every field the move widened.
    pub widened_fields: Vec<WidenedField>,
    /// The widening totals.
    pub widening: WideningSummary,
    /// The page old top docs were appended to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub old_top_docs: Option<OldTopDocsPage>,
    /// Every folder the move carries away.
    pub carried: Vec<CarriedFolder>,
    /// The path pairs the move rewrites.
    pub rewrites: Vec<PathRewrite>,
    /// The source folders standing inside the moved folder.
    pub child_folders: BTreeSet<String>,
}
