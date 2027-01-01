//! What:
//!  The allow-list line options,
//!  context and answer records.
//! Why:
//!  Each allow-list branch reads one line with the placement records and the
//!  two source readings and answers the lines the list keeps and adds.
//!  Captured from `package/git-policy/cli/bin/native-source-folder-move-types.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import type { AllowLineAnswer, AllowLineContext, AllowLineOptions } from './native-source-folder-move-types.ts';
//! ```

/// Import the moved path and added line records they embed.
use crate::source_move_model_records::MovedPath;
/// Import the shared added-line proof.
use crate::source_move_model_report_records::AddedAllowLine;
/// Import the placement records they read.
use crate::source_placement::FilePlacement;
/// What:
///  `SplitIndexPlacement` is one old index read into one new index for a target folder.
///  Its sibling `FilePlacement` is one placed file rather than a split index.
/// Why:
///  a line naming a re-exported name moves with the split index that carries it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const split: SplitIndexPlacement = answer.splitIndexes[0];
/// ```
use crate::source_placement::SplitIndexPlacement;
/// Import the group record and its wire serializer.
use crate::source_placement_group_record::TheGroupOfEachTargetFolder;
/// Import serialization support for the allow-list records.
use serde::Serialize;
/// Import sorted maps and sets for source text and folder uses.
use std::collections::BTreeMap;
/// What:
///  `BTreeSet` is a sorted set of folder names or lines.
///  Its sibling `HashSet` would give those entries no stable order.
/// Why:
///  the allow-list context keeps each target folder and each line once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const targets = new Set<string>();
/// ```
use std::collections::BTreeSet;

/// What:
///  What one line of the folder rule's allow list is rewritten with.
/// Why:
///  Every branch of the allow-list reading needs the line,
///  the placement table,
///  both source readings and the target folder maps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AllowLineOptions = { line; oldFolder; sourceFolder; placements; links; oldSourceText; newSourceText; folderPaths; modulePaths; crateRoot; sourceRoot; group; splitIndexes; levelTake };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AllowLineOptions {
    /// The line as the list writes it.
    pub line: String,
    /// The old folder's own name.
    pub old_folder: String,
    /// The source folder's path under `src/`.
    pub source_folder: String,
    /// Every placed file with the rule that placed it.
    pub placements: Vec<FilePlacement>,
    /// Every `uses/` link the move renames.
    pub links: Vec<MovedPath>,
    /// Every source file's text before the move.
    pub old_source_text: BTreeMap<String, String>,
    /// Every source file's text after the move.
    pub new_source_text: BTreeMap<String, String>,
    /// The path under `src/` each target folder has after the move.
    pub folder_paths: BTreeMap<String, String>,
    /// The segments each target folder is named by after the move.
    pub module_paths: BTreeMap<String, String>,
    /// The crate's root.
    pub crate_root: String,
    /// The crate's source root under `src/`.
    pub source_root: String,
    /// The group record the allow-list branches read.
    #[serde(serialize_with = "crate::source_move_model_group_wire::serialize_group")]
    pub group: TheGroupOfEachTargetFolder,
    /// Each index the folder's own index was split into.
    pub split_indexes: Vec<SplitIndexPlacement>,
    /// Whether this move takes the source root's own level.
    pub level_take: bool,
}

/// What:
///  What one allow-list branch is handed beyond the line's options.
/// Why:
///  The branches read the split words,
///  the old path and each target folder's uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AllowLineContext = AllowLineOptions & { words; oldPath; second; eachTarget; usedByTarget };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AllowLineContext {
    /// The shared options of the line.
    #[serde(flatten)]
    pub options: AllowLineOptions,
    /// The line's words,
    /// split on single spaces.
    pub words: Vec<String>,
    /// The old folder's path as the allow list spells it.
    pub old_path: String,
    /// The line's second word.
    pub second: String,
    /// The target folders this move writes,
    /// each once.
    pub each_target: Vec<String>,
    /// The folders each target folder's moved files use after the move.
    pub used_by_target: BTreeMap<String, BTreeSet<String>>,
}

/// What:
///  The lines one allow-list line becomes.
/// Why:
///  A branch reports the lines the list keeps and the proved lines it adds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AllowLineAnswer = { lines: readonly string[]; added: readonly AddedAllowLine[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AllowLineAnswer {
    /// The lines the list keeps.
    pub lines: Vec<String>,
    /// Each line the fan-out adds with its proof.
    pub added: Vec<AddedAllowLine>,
}
