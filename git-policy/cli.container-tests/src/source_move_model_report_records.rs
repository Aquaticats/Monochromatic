//! What:
//!  The public report records one source-folder move answers with.
//! Why:
//!  A caller prints the move's outcome and fixture checks compare its wire keys,
//!  so every field keeps the TypeScript camelCase name and optional fields vanish
//!  when nothing stands there.
//!  Captured from `package/git-policy/cli/bin/native-source-folder-move-types.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import type { MoveReport } from './native-source-folder-move-types.ts';
//! ```

/// Import the placement records a report embeds.
use crate::source_placement::FilePlacement;
/// What:
///  `RefusedFile` is one file the planning data places nothing for,
///  with its refusal sentence.
///  Its sibling `FilePlacement` is one placed file instead.
/// Why:
///  a report lists the refused files beside the placements.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refused: RefusedFile = { path, message };
/// ```
use crate::source_placement::RefusedFile;
/// What:
///  `SplitIndexPlacement` is one old index read into one new index for a target folder.
///  Its sibling `FilePlacement` is one placed file rather than a split index.
/// Why:
///  a report lists every split index the move wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const split: SplitIndexPlacement = answer.splitIndexes[0];
/// ```
use crate::source_placement::SplitIndexPlacement;
/// Import serialization support for the report shapes.
use serde::Serialize;
/// Import sorted maps for first-word counts.
use std::collections::BTreeMap;

/// What:
///  The two ends of one moved path,
///  each relative to the crate's root.
/// Why:
///  Every move record pairs an old path with the path it stands at now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MovedPath = { from: string; to: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MovedPath {
    /// The path the file stood at.
    pub from: String,
    /// The path the file stands at now.
    pub to: String,
}

/// What:
///  One file whose text the move rewrote,
///  with the changed line numbers.
/// Why:
///  The report tells a reader which lines of a rewritten file moved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RewrittenFile = { path: string; lines: readonly number[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RewrittenFile {
    /// The path under the crate's root after the move.
    pub path: String,
    /// The one-based line numbers whose text changed.
    pub lines: Vec<usize>,
}

/// What:
///  One line the move added to the folder rule's allow list,
///  with its proof.
/// Why:
///  An added allow line must carry the file pair that proves its use stood before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AddedAllowLine = { line: string; usedBy: readonly string[]; stoodBefore: readonly string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AddedAllowLine {
    /// The line as it now stands.
    pub line: String,
    /// The files that make the use,
    /// named before the move.
    pub used_by: Vec<String>,
    /// Where the same use stood before the move.
    pub stood_before: Vec<String>,
}

/// What:
///  One allow-list line whose key named the moved folder,
///  with its new keys.
/// Why:
///  A single old line can fan out under several target folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RenamedAllowLine = { from: string; to: readonly string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AllowListRenamedLine {
    /// The key the line named before the move.
    pub from: String,
    /// The keys the line stands under after the move.
    pub to: Vec<String>,
}

/// What:
///  What the move did to `layout-allow-list/folder-rule.txt`.
/// Why:
///  A dry run and a real run report the same line counts,
///  keys and added lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AllowListReport = { path; beforeLines; afterLines; beforeByFirstWord; afterByFirstWord; renamed; deleted; added };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AllowListReport {
    /// The allow-list file the report is about.
    pub path: String,
    /// The line count before the move.
    pub before_lines: usize,
    /// The line count after the move.
    pub after_lines: usize,
    /// The count of each first word before the move.
    pub before_by_first_word: BTreeMap<String, usize>,
    /// The count of each first word after the move.
    pub after_by_first_word: BTreeMap<String, usize>,
    /// Each line whose key named the moved folder.
    pub renamed: Vec<AllowListRenamedLine>,
    /// Each line the move emptied.
    pub deleted: Vec<String>,
    /// Each line the move wrote,
    /// with its proof.
    pub added: Vec<AddedAllowLine>,
}

/// What:
///  One field a move widens,
///  with the type whose visibility it takes.
/// Why:
///  A widened field is reported as an upper bound of reachable users.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WidenedField = { file: string; line: number; type: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WidenedField {
    /// The declaring file's path under the crate root before the move.
    pub file: String,
    /// The one-based line the field stands on.
    pub line: usize,
    /// The type the field belongs to.
    #[serde(rename = "type")]
    pub type_name: String,
}

/// What:
///  One item a move widens to `pub(crate)`,
///  with the user reaching it.
/// Why:
///  The proof names the declaring file,
///  line,
///  item and user folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Widened = { file: string; line: number; item: string; usedBy: string; folder: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Widened {
    /// The declaring file's path under the crate root before the move.
    pub file: String,
    /// The one-based line the declaration stands on.
    pub line: usize,
    /// The item's name.
    pub item: String,
    /// The user's path under the crate root as the proof read it.
    pub used_by: String,
    /// The folder the user stands in after the move.
    pub folder: String,
}

/// What:
///  What one target folder's index carries and the orders the page gives.
/// Why:
///  A caller reports whether the move wrote the list and the block's sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type IndexReport = { path; blockOrder; writtenOrder; wroteList; jobSentence?; usesRow? };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexReport {
    /// The index file under the crate's root.
    pub path: String,
    /// The files the block lists in block order.
    pub block_order: Vec<String>,
    /// The files the index lists in the index's own order.
    pub written_order: Vec<String>,
    /// Whether the move wrote the file list.
    pub wrote_list: bool,
    /// The folder's job sentence from the target tree block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub job_sentence: Option<String>,
    /// The block's `uses/` row,
    /// when the block has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uses_row: Option<Vec<String>>,
}

/// What:
///  How many source-root entries a level take moves up beside the folder.
/// Why:
///  A dry run tells a person the count before anything moves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LevelTake = { entries: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LevelTake {
    /// How many entries of the source root's folder move up.
    pub entries: usize,
}

/// What:
///  The published-name list's line count and renamed keys in the report.
/// Why:
///  A caller prints how many lines the list has and how many keys moved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReportItemList = { path: string; lines: number; renamed: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReportItemList {
    /// The published-name list's path.
    pub path: String,
    /// The list's line count.
    pub lines: usize,
    /// How many keys the move renamed in it.
    pub renamed: usize,
}

/// What:
///  What widening added,
///  both written lines and fields.
/// Why:
///  Reports and write plans print the same three widening totals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WideningSummary = { lines: number; outsideTests: number; fields: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WideningSummary {
    /// The lines the widening adds.
    pub lines: usize,
    /// How many of those lines stand in test-only files.
    pub outside_tests: usize,
    /// How many fields the widening reaches,
    /// an upper bound.
    pub fields: usize,
}

/// What:
///  The check command a move ran and its exit status.
/// Why:
///  A stopped move reports the exact command and exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MoveCheckReport = { command: string; exitCode: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MoveCheckReport {
    /// The command text the move ran.
    pub command: String,
    /// The exit status the command answered.
    pub exit_code: i32,
}

/// What:
///  The commit a move made,
///  with its message,
///  pathspecs and hash.
/// Why:
///  The report names what the wrapper committed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MoveCommitReport = { message: string; paths: readonly string[]; hash: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MoveCommitReport {
    /// The commit message the move used.
    pub message: String,
    /// The pathspecs the move committed.
    pub paths: Vec<String>,
    /// The hash the wrapper answered.
    pub hash: String,
}

/// What:
///  What one move did,
///  for the caller to print.
/// Why:
///  The dry run and the real run share one report whose optional fields appear only when that step ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MoveReport = { dryRun; levelTake?; nothingToMove; sourceFolder; targetFolders; placements; refused; moved; rewritten; allowList?; itemList?; index; reportedTargetFolders; splitIndexes; removed; formatted; widened; widenedFields; widening; startCommit?; check?; commit? };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MoveReport {
    /// Whether this run was a dry run.
    pub dry_run: bool,
    /// How the move takes the source root's level,
    /// when it does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level_take: Option<LevelTake>,
    /// Whether every file already stood at its row's path.
    pub nothing_to_move: bool,
    /// The source folder's path under `src/`.
    pub source_folder: String,
    /// The target folders the moved files went to.
    pub target_folders: Vec<String>,
    /// Every placed file with the rule that placed it.
    pub placements: Vec<FilePlacement>,
    /// Every file the data placed nothing for.
    pub refused: Vec<RefusedFile>,
    /// Every path the move renamed.
    pub moved: Vec<MovedPath>,
    /// Every file outside the moved folder whose text changed.
    pub rewritten: Vec<RewrittenFile>,
    /// What the allow list did,
    /// when the move touched it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_list: Option<AllowListReport>,
    /// The published-name list's counts,
    /// when the move touched it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item_list: Option<ReportItemList>,
    /// What each target folder's index carries.
    pub index: Vec<IndexReport>,
    /// Every target folder an index splitting reported.
    pub reported_target_folders: Vec<String>,
    /// Each index a split wrote with its path and lines.
    pub split_indexes: Vec<SplitIndexPlacement>,
    /// Every path the move removed.
    pub removed: Vec<String>,
    /// Every Rust file the move formatted,
    /// in code unit order.
    pub formatted: Vec<String>,
    /// Every item the move widened.
    pub widened: Vec<Widened>,
    /// Every field the move widened.
    pub widened_fields: Vec<WidenedField>,
    /// The widening totals.
    pub widening: WideningSummary,
    /// The commit the move started from,
    /// when it recorded one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_commit: Option<String>,
    /// The check command and its exit status,
    /// when the move ran one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check: Option<MoveCheckReport>,
    /// The commit the move made,
    /// when it committed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commit: Option<MoveCommitReport>,
}
