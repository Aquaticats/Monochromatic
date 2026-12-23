//! What:
//!  The typed allow-list change set and the narrow input records the allow-list port reads.
//! Why:
//!  The allow-list family reports changed lines,
//!  proofs,
//!  graph edges and link moves through one wire shape,
//!  and its functions read placements,
//!  source texts,
//!  folder paths and group records.
//!  The wider source-move model is owned elsewhere,
//!  so this module keeps only the records this group needs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import type { AddedAllowLine, AllowListReport, FilePlacement, SplitIndexPlacement } from './native-source-folder-move-types.ts';
//! ```

/// Import serialization support for wire records.
use serde::Serialize;
/// Import the ordered string set for link and graph inputs.
use crate::source_move_allow_collections::OrderedStringMap;
/// Import the ordered string map for link and graph inputs.
use crate::source_move_allow_collections::OrderedStringSet;
/// Import the group record types the path rules read.
use crate::source_placement_group_record::TheGroupOfEachTargetFolder;

/// One moved path,
/// each end under the crate's root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MovedPath = { from: string; to: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MovedPath {
    /// The path before the move.
    pub from: String,
    /// The path after the move.
    pub to: String,
}

/// One added allow-list line with the files that prove it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AddedAllowLine = { line: string; usedBy: string[]; stoodBefore: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AddedAllowLine {
    /// The line as it now stands.
    pub line: String,
    /// The files that make the use,
    /// named as the tree held them before the move.
    pub used_by: Vec<String>,
    /// Where the same use stood before the move.
    pub stood_before: Vec<String>,
}

/// One line the move wrote in place of an old line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RenamedAllowLine = { from: string; to: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RenamedAllowLine {
    /// The line before the move.
    pub from: String,
    /// The lines that replace it.
    pub to: Vec<String>,
}

/// What the move did to the folder rule's allow list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AllowListReport = { path: string; beforeLines: number; afterLines: number; beforeByFirstWord: Record<string, number>; afterByFirstWord: Record<string, number>; renamed: RenamedAllowLine[]; deleted: string[]; added: AddedAllowLine[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AllowListReport {
    /// The file the report is about.
    pub path: String,
    /// The line count before the move.
    pub before_lines: usize,
    /// The line count after the move.
    pub after_lines: usize,
    /// The count of each first word before the move.
    pub before_by_first_word: OrderedStringMap<usize>,
    /// The count of each first word after the move.
    pub after_by_first_word: OrderedStringMap<usize>,
    /// Each line whose key named the moved folder.
    pub renamed: Vec<RenamedAllowLine>,
    /// Each line the move emptied.
    pub deleted: Vec<String>,
    /// Each line the move added with its proof.
    pub added: Vec<AddedAllowLine>,
}

/// The allow list's new text and what the move reports about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlannedAllowList = { path: string; text: string; report: AllowListReport };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlannedAllowList {
    /// The allow-list path relative to the crate root.
    pub path: String,
    /// The new allow-list text.
    pub text: String,
    /// What the move did to its lines.
    pub report: AllowListReport,
}

/// One line a fan-out wrote,
/// with the proof of each added line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AllowLineAnswer = { lines: string[]; added: AddedAllowLine[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AllowLineAnswer {
    /// The lines the list keeps.
    pub lines: Vec<String>,
    /// Each extra line with its proof.
    pub added: Vec<AddedAllowLine>,
}

/// The answer of the allow-list line reading,
/// including its no-answer sentinel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AllowLineResult = AllowLineAnswer | typeof NO_ALLOW_LINE_ANSWER;
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum AllowLineResult {
    /// A branch answered the line.
    Answered(
        /// What:
        ///     `AllowLineAnswer` is the lines a branch wrote and the proofs it kept beside them.
        ///     Its sibling `NoAllowLineAnswer` says no branch matched the line at all.
        /// Why:
        ///     a `serde(untagged)` serialisation then writes the answer's own object shape.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// type AllowLineResult = AllowLineAnswer;
        /// ```
        AllowLineAnswer,
    ),
    /// No branch answered the line.
    NotThisLine(
        /// What:
        ///     `NoAllowLineAnswer` is the sentinel value a branch returns when the line is not its shape.
        ///     Its sibling an `Option` would serialise as `null` rather than the sentinel the fixtures compare.
        /// Why:
        ///     dispatch moves on to the next branch only on this value.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// type NoAllowLineAnswer = 'NO_ALLOW_LINE_ANSWER';
        /// ```
        NoAllowLineAnswer,
    ),
}

/// The explicit spelling of the TypeScript no-answer sentinel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Symbol('every reading of the line answered none');
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NoAllowLineAnswer {
    /// The sentinel description,
    /// matching the captured corpus.
    pub sentinel: String,
}

/// The no-answer sentinel value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// NO_ALLOW_LINE_ANSWER;
/// ```
pub fn no_allow_line_answer() -> AllowLineResult {
    return AllowLineResult::NotThisLine(NoAllowLineAnswer {
        sentinel: "every reading of the line answered none".to_string(),
    });
}

/// A pair of files proving one added line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AllowLineProof = { usedBy: string[]; stoodBefore: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AllowLineProof {
    /// The files that make the use.
    pub used_by: Vec<String>,
    /// Where the same use stood before the move.
    pub stood_before: Vec<String>,
}

/// One placement of a source file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AllowFilePlacement = { source: string; module: string; target: string; targetModule: string; targetFolder: string; modulePath: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AllowFilePlacement {
    /// The file's path under `src/`.
    pub source: String,
    /// Its module name today.
    pub module: String,
    /// Its path under `src/` after the move.
    pub target: String,
    /// The module name after the move.
    pub target_module: String,
    /// The target folder's name under `src/`.
    pub target_folder: String,
    /// The segments that name the file's folder after the move.
    pub module_path: String,
}

/// One split index read by the allow-list proof.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AllowSplitIndex = { source: string; targetFolder: string; target: string; modulePath: string; reexportedNames: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AllowSplitIndex {
    /// The old index's path under `src/`.
    pub source: String,
    /// The target folder's name under `src/`.
    pub target_folder: String,
    /// The new index's path under `src/`.
    pub target: String,
    /// The segments that name the target folder.
    pub module_path: String,
    /// The names the old index re-exports into this folder.
    pub reexported_names: Vec<String>,
}

/// The direction the moved folder sits on a two-ended line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MovedEnd = 'left' | 'right';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MovedEnd {
    /// The moved folder stands at the first endpoint.
    Left,
    /// The moved folder stands at the second endpoint.
    Right,
}

/// One folder graph edge with its user and moved-file proof.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PostMoveFolderGraph = { folderOfFile: Map<string, string>; edges: Map<string, Set<string>>; userOf: Map<string, string>; movedOf: Map<string, string> };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PostMoveFolderGraph {
    /// The folder each source path stands in after the move.
    pub folder_of_file: OrderedStringMap<String>,
    /// Each folder's outgoing edges.
    pub edges: OrderedStringMap<OrderedStringSet>,
    /// The file that makes each `from -> to` use.
    pub user_of: OrderedStringMap<String>,
    /// The moved file each `from -> to` use named.
    pub moved_of: OrderedStringMap<String>,
}

/// The graph read by reconciliation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReconcileGraph = { edges: Map<string, Set<string>>; userOf: Map<string, string>; movedOf: Map<string, string> };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ReconcileGraph {
    /// Each folder's outgoing edges.
    pub edges: OrderedStringMap<OrderedStringSet>,
    /// The file that makes each `from -> to` use.
    pub user_of: OrderedStringMap<String>,
    /// The moved file each `from -> to` use named.
    pub moved_of: OrderedStringMap<String>,
}

/// What reconciliation did to the lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReconcileAnswer = { lines: string[]; added: AddedAllowLine[]; deleted: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReconcileAnswer {
    /// The lines kept after reconciliation.
    pub lines: Vec<String>,
    /// Each line reconciliation added with its proof.
    pub added: Vec<AddedAllowLine>,
    /// Each line reconciliation dropped.
    pub deleted: Vec<String>,
}

/// The narrow input the allow-list line reading consumes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AllowLineOptions = { line: string; oldFolder: string; sourceFolder: string; placements: AllowFilePlacement[]; links: MovedPath[]; oldSourceText: Map<string, string>; newSourceText: Map<string, string>; folderPaths: Map<string, string>; modulePaths: Map<string, string>; crateRoot: string; sourceRoot: string; group: TheGroupOfEachTargetFolder; splitIndexes: AllowSplitIndex[]; levelTake: boolean };
/// ```
#[derive(Debug, Clone)]
pub struct AllowLineOptions {
    /// The line as the list writes it.
    pub line: String,
    /// The old folder's name.
    pub old_folder: String,
    /// The source folder's path under `src/`.
    pub source_folder: String,
    /// Every placed file.
    pub placements: Vec<AllowFilePlacement>,
    /// Every link the move writes.
    pub links: Vec<MovedPath>,
    /// Every source text before the move.
    pub old_source_text: OrderedStringMap<String>,
    /// Every source text after the move.
    pub new_source_text: OrderedStringMap<String>,
    /// Each target folder's path after the move.
    pub folder_paths: OrderedStringMap<String>,
    /// Each target folder's module path after the move.
    pub module_paths: OrderedStringMap<String>,
    /// The crate root.
    pub crate_root: String,
    /// The crate's source root under `src/`.
    pub source_root: String,
    /// The group record the path rules read.
    pub group: TheGroupOfEachTargetFolder,
    /// Each index a split folder answered.
    pub split_indexes: Vec<AllowSplitIndex>,
    /// Whether the move takes the source root's level.
    pub level_take: bool,
}

/// One line branch's context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AllowLineContext = AllowLineOptions & { words: string[]; oldPath: string; second: string; eachTarget: string[]; usedByTarget: Map<string, Set<string>> };
/// ```
#[derive(Debug, Clone)]
pub struct AllowLineContext {
    /// The shared line options.
    pub options: AllowLineOptions,
    /// The line's words split on single spaces.
    pub words: Vec<String>,
    /// The old folder's path as the allow list spells it.
    pub old_path: String,
    /// The line's second word.
    pub second: String,
    /// The target folders this move writes.
    pub each_target: Vec<String>,
    /// The folders each target folder's moved files use after the move.
    pub used_by_target: OrderedStringMap<OrderedStringSet>,
}

/// The input of `summaryMissingLines`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SummaryMissingLinesInput = { words: string[]; group: string; placements: AllowFilePlacement[]; oldSourceText: Map<string, string>; folderPaths: Map<string, string>; crateRoot: string; sourceRoot: string; groupRecord: TheGroupOfEachTargetFolder; splitIndexes: AllowSplitIndex[]; levelTake: boolean };
/// ```
#[derive(Debug, Clone)]
pub struct SummaryMissingLinesInput {
    /// The line's words.
    pub words: Vec<String>,
    /// The line's group path.
    pub group: String,
    /// Every placed file.
    pub placements: Vec<AllowFilePlacement>,
    /// Every source text before the move.
    pub old_source_text: OrderedStringMap<String>,
    /// Each target folder's path after the move.
    pub folder_paths: OrderedStringMap<String>,
    /// The crate root.
    pub crate_root: String,
    /// The crate's source root.
    pub source_root: String,
    /// The group record.
    pub group_record: TheGroupOfEachTargetFolder,
    /// Each split index answer.
    pub split_indexes: Vec<AllowSplitIndex>,
    /// Whether the move takes the source root's level.
    pub level_take: bool,
}

/// The input of `splitUseLine`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SplitUseLineInput = { other: string; placements: AllowFilePlacement[]; oldSourceText: Map<string, string>; movedEnd: MovedEnd; folderPaths: Map<string, string>; splitIndexes: AllowSplitIndex[]; sourceRoot: string; levelTake: boolean };
/// ```
#[derive(Debug, Clone)]
pub struct SplitUseLineInput {
    /// The line's first endpoint.
    pub other: String,
    /// Every placed file.
    pub placements: Vec<AllowFilePlacement>,
    /// Every source text before the move.
    pub old_source_text: OrderedStringMap<String>,
    /// Which end names the moved folder.
    pub moved_end: MovedEnd,
    /// Each target folder's path after the move.
    pub folder_paths: OrderedStringMap<String>,
    /// Each split index answer.
    pub split_indexes: Vec<AllowSplitIndex>,
    /// The crate's source root.
    pub source_root: String,
    /// Whether the move takes the source root's level.
    pub level_take: bool,
}

/// The input of `useProof`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UseProofInput = { placements: AllowFilePlacement[]; oldSourceText: Map<string, string>; folder: string; target: string; movedEnd: MovedEnd; splitIndexes: AllowSplitIndex[]; sourceRoot: string; belowOnly?: boolean };
/// ```
#[derive(Debug, Clone)]
pub struct UseProofInput {
    /// Every placed file.
    pub placements: Vec<AllowFilePlacement>,
    /// Every source text before the move.
    pub old_source_text: OrderedStringMap<String>,
    /// The folder's own path under `src/`.
    pub folder: String,
    /// The target folder the line names.
    pub target: String,
    /// Which end names the moved folder.
    pub moved_end: MovedEnd,
    /// Each split index answer.
    pub split_indexes: Vec<AllowSplitIndex>,
    /// The crate's source root.
    pub source_root: String,
    /// Whether only users below the target folder are proved.
    pub below_only: bool,
}

/// The input of `namesGroupProof`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NamesGroupProofInput = { placements: AllowFilePlacement[]; oldSourceText: Map<string, string>; target: string; groupPath: string; sourceRoot: string };
/// ```
#[derive(Debug, Clone)]
pub struct NamesGroupProofInput {
    /// Every placed file.
    pub placements: Vec<AllowFilePlacement>,
    /// Every source text before the move.
    pub old_source_text: OrderedStringMap<String>,
    /// The target folder the line names.
    pub target: String,
    /// The group folder's path under `src/`.
    pub group_path: String,
    /// The crate's source root.
    pub source_root: String,
}

/// The input of `postMoveFolderGraph`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PostMoveFolderGraphInput = { placements: AllowFilePlacement[]; newSourceText: Map<string, string>; levelTake: boolean; sourceRoot: string; unlinked: Set<string> };
/// ```
#[derive(Debug, Clone)]
pub struct PostMoveFolderGraphInput {
    /// Every placed file.
    pub placements: Vec<AllowFilePlacement>,
    /// Every source text after the move.
    pub new_source_text: OrderedStringMap<String>,
    /// Whether the move takes the source root's level.
    pub level_take: bool,
    /// The crate's source root.
    pub source_root: String,
    /// The paths the move removes.
    pub unlinked: OrderedStringSet,
}

/// The input of `planAllowList`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlanAllowListInput = { crateRoot: string; oldFolder: string; sourceFolder: string; placements: AllowFilePlacement[]; links: MovedPath[]; removed: string[]; oldSourceText: Map<string, string>; newSourceText: Map<string, string>; folderPaths: Map<string, string>; modulePaths: Map<string, string>; levelTake: boolean; sourceRoot: string; group: TheGroupOfEachTargetFolder; splitIndexes: AllowSplitIndex[] };
/// ```
#[derive(Debug, Clone)]
pub struct PlanAllowListInput {
    /// The crate root holding the allow-list file.
    pub crate_root: String,
    /// The old folder's name.
    pub old_folder: String,
    /// The source folder's path under `src/`.
    pub source_folder: String,
    /// Every placed file.
    pub placements: Vec<AllowFilePlacement>,
    /// Every renamed link.
    pub links: Vec<MovedPath>,
    /// The paths the move removes.
    pub removed: Vec<String>,
    /// Every source text before the move.
    pub old_source_text: OrderedStringMap<String>,
    /// Every source text after the move.
    pub new_source_text: OrderedStringMap<String>,
    /// Each target folder's path after the move.
    pub folder_paths: OrderedStringMap<String>,
    /// Each target folder's module path after the move.
    pub module_paths: OrderedStringMap<String>,
    /// Whether the move takes the source root's level.
    pub level_take: bool,
    /// The crate's source root.
    pub source_root: String,
    /// The group record.
    pub group: TheGroupOfEachTargetFolder,
    /// Each split index answer.
    pub split_indexes: Vec<AllowSplitIndex>,
}

/// The input of `refuseLinesNamingAFolderTheMoveTookAway`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RefuseLinesInput = { lines: string[]; stoodOn: Map<string, string>; placements: AllowFilePlacement[]; removed: string[]; oldSourceText: Map<string, string>; oldPath: string; levelTake: boolean; sourceRoot: string };
/// ```
#[derive(Debug, Clone)]
pub struct RefuseLinesInput {
    /// The lines the list would hold.
    pub lines: Vec<String>,
    /// The line each replacement stands on.
    pub stood_on: OrderedStringMap<String>,
    /// Every placed file.
    pub placements: Vec<AllowFilePlacement>,
    /// The paths the move removes.
    pub removed: Vec<String>,
    /// Every source text before the move.
    pub old_source_text: OrderedStringMap<String>,
    /// The moved folder's path as the list spells it.
    pub old_path: String,
    /// Whether the move takes the source root's level.
    pub level_take: bool,
    /// The crate's source root.
    pub source_root: String,
}

/// The input of `reconcileUseLines`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReconcileUseLinesInput = { lines: string[]; graph: ReconcileGraph; targetPaths: Set<string>; linkPaths: Set<string> };
/// ```
#[derive(Debug, Clone)]
pub struct ReconcileUseLinesInput {
    /// The lines the list holds after the move.
    pub lines: Vec<String>,
    /// The folder graph the move leaves.
    pub graph: ReconcileGraph,
    /// The target folders' paths.
    pub target_paths: OrderedStringSet,
    /// The link paths that stand after the move.
    pub link_paths: OrderedStringSet,
}
