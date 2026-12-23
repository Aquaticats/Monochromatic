//! What:
//!  Narrow report view traits the sweep and runner printers read.
//! Why:
//!  The shared source-move data model owns the top-level report records,
//!  so this group reads only the fields each printed line needs
//!  through small traits a caller can implement for those records.
//!  Captured from `package/git-policy/cli/bin/native-source-folder-move-types.ts`
//!  and the report printers of the sweep and the file and folder runners.

/// Import the placement records the printers read directly.
use crate::source_placement::{
    FilePlacement,
    RefusedFile,
    SplitIndexPlacement,
};

/// One moved path's old and new spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MovedPath = { readonly from: string; readonly to: string };
/// ```
pub trait MovedPathView {
    /// The path the file or link stood at.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// moved.from
    /// ```
    fn from(&self) -> &str;

    /// The path the file or link stands at after the move.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// moved.to
    /// ```
    fn to(&self) -> &str;
}

/// One rewritten file and the line numbers the move changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RewrittenFile = { readonly path: string; readonly lines: readonly number[] };
/// ```
pub trait RewrittenFileView {
    /// The file's path under the crate's root.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// written.path
    /// ```
    fn path(&self) -> &str;

    /// The one-based changed line numbers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// written.lines
    /// ```
    fn lines(&self) -> &[usize];
}

/// One item a move widened with the user that reaches it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Widened = { readonly file: string; readonly line: number; readonly item: string; readonly usedBy: string; readonly folder: string };
/// ```
pub trait WidenedView {
    /// The declaring file's path before the move.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wide.file
    /// ```
    fn file(&self) -> &str;

    /// The one-based line the declaration stands on.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wide.line
    /// ```
    fn line(&self) -> usize;

    /// The widened item's name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wide.item
    /// ```
    fn item(&self) -> &str;

    /// The user's path that reaches the item.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wide.usedBy
    /// ```
    fn used_by(&self) -> &str;

    /// The folder the user stands in after the move.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wide.folder
    /// ```
    fn folder(&self) -> &str;
}

/// The line and field counts one move widens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Widening = { readonly lines: number; readonly outsideTests: number; readonly fields: number };
/// ```
pub trait WideningView {
    /// How many lines the widening writes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// widening.lines
    /// ```
    fn lines(&self) -> usize;

    /// How many widened lines stand outside tests.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// widening.outsideTests
    /// ```
    fn outside_tests(&self) -> usize;

    /// The upper-bound count of widened fields.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// widening.fields
    /// ```
    fn fields(&self) -> usize;
}

/// One target folder index report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type IndexReport = { readonly path: string; readonly blockOrder: readonly string[]; readonly writtenOrder: readonly string[]; readonly wroteList: boolean; readonly jobSentence?: string; readonly usesRow?: readonly string[] };
/// ```
pub trait IndexReportView {
    /// The index file's path under the crate's root.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// index.path
    /// ```
    fn path(&self) -> &str;

    /// The target tree block's file order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// index.blockOrder
    /// ```
    fn block_order(&self) -> &[String];

    /// The order the index lists its files in.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// index.writtenOrder
    /// ```
    fn written_order(&self) -> &[String];

    /// Whether the move wrote the index's file list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// index.wroteList
    /// ```
    fn wrote_list(&self) -> bool;

    /// The folder's job sentence,
    /// when the block gives one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// index.jobSentence
    /// ```
    fn job_sentence(&self) -> Option<&str>;

    /// The block's `uses/` row,
    /// when the block has one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// index.usesRow
    /// ```
    fn uses_row(&self) -> Option<&[String]>;
}

/// One allow-list line the move added with its proof.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AddedAllowLine = { readonly line: string; readonly usedBy: readonly string[]; readonly stoodBefore: readonly string[] };
/// ```
pub trait AddedAllowLineView {
    /// The line as it now stands.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// added.line
    /// ```
    fn line(&self) -> &str;

    /// The files that make the use.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// added.usedBy
    /// ```
    fn used_by(&self) -> &[String];

    /// Where the same use stood before the move.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// added.stoodBefore
    /// ```
    fn stood_before(&self) -> &[String];
}

/// One allow-list line whose key changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RenamedAllowLine = { readonly from: string; readonly to: readonly string[] };
/// ```
pub trait RenamedAllowLineView {
    /// The old key.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// renamed.from
    /// ```
    fn from(&self) -> &str;

    /// The keys it stands under now.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// renamed.to
    /// ```
    fn to(&self) -> &[String];
}

/// What a move did to the folder rule's allow list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AllowListReport = { readonly path: string; readonly beforeLines: number; readonly afterLines: number; readonly renamed: readonly RenamedAllowLine[]; readonly deleted: readonly string[]; readonly added: readonly AddedAllowLine[] };
/// ```
pub trait AllowListReportView {
    /// The allow-list line the move added.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// allowList.added[0]
    /// ```
    type Added: AddedAllowLineView;

    /// The allow-list line the move renamed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// allowList.renamed[0]
    /// ```
    type Renamed: RenamedAllowLineView;

    /// The allow-list file's path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// allowList.path
    /// ```
    fn path(&self) -> &str;

    /// The line count before the move.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// allowList.beforeLines
    /// ```
    fn before_lines(&self) -> usize;

    /// The line count after the move.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// allowList.afterLines
    /// ```
    fn after_lines(&self) -> usize;

    /// Each line the move renamed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// allowList.renamed
    /// ```
    fn renamed(&self) -> &[Self::Renamed];

    /// Each line the move deleted.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// allowList.deleted
    /// ```
    fn deleted(&self) -> &[String];

    /// Each line the move added.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// allowList.added
    /// ```
    fn added(&self) -> &[Self::Added];
}

/// The published-name list report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ItemListReport = { readonly path: string; readonly lines: number; readonly renamed: number };
/// ```
pub trait ItemListView {
    /// The list file's path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// itemList.path
    /// ```
    fn path(&self) -> &str;

    /// The list's line count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// itemList.lines
    /// ```
    fn lines(&self) -> usize;

    /// How many keys the move renamed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// itemList.renamed
    /// ```
    fn renamed(&self) -> usize;
}

/// The check command a move ran before its commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CheckReport = { readonly command: string; readonly exitCode: number };
/// ```
pub trait CheckView {
    /// The check command's words.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// check.command
    /// ```
    fn command(&self) -> &str;

    /// The check command's exit status.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// check.exitCode
    /// ```
    fn exit_code(&self) -> i32;
}

/// The commit a move made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommitReport = { readonly message: string; readonly paths: readonly string[]; readonly hash: string };
/// ```
pub trait CommitView {
    /// The commit message's whole text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// commit.message
    /// ```
    fn message(&self) -> &str;

    /// The paths the commit holds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// commit.paths
    /// ```
    fn paths(&self) -> &[String];

    /// The hash the wrapper answered for the commit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// commit.hash
    /// ```
    fn hash(&self) -> &str;
}

/// The fields the sweep and runner printers read from one move report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MoveReport = { ... };
/// ```
pub trait MoveReportView {
    /// The moved-path record this report carries.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// report.moved[0]
    /// ```
    type MovedPath: MovedPathView;

    /// The rewritten-file record this report carries.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// report.rewritten[0]
    /// ```
    type RewrittenFile: RewrittenFileView;

    /// The index record this report carries.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// report.index[0]
    /// ```
    type Index: IndexReportView;

    /// The widened-item record this report carries.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// report.widened[0]
    /// ```
    type Widened: WidenedView;

    /// The widening count record this report carries.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// report.widening
    /// ```
    type Widening: WideningView;

    /// The allow-list report this report carries.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// report.allowList
    /// ```
    type AllowList: AllowListReportView;

    /// The published-name list report this report carries.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// report.itemList
    /// ```
    type ItemList: ItemListView;

    /// The check record this report carries.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// report.check
    /// ```
    type Check: CheckView;

    /// The commit record this report carries.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// report.commit
    /// ```
    type Commit: CommitView;

    /// Whether the move wrote nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// report.dryRun
    /// ```
    fn dry_run(&self) -> bool;

    /// Whether every file already stood where its row sends it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// report.nothingToMove
    /// ```
    fn nothing_to_move(&self) -> bool;

    /// The source folder's path under `src/`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// report.sourceFolder
    /// ```
    fn source_folder(&self) -> &str;

    /// The target folders the move wrote.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// report.targetFolders
    /// ```
    fn target_folders(&self) -> &[String];

    /// Every placed file with its rule.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// report.placements
    /// ```
    fn placements(&self) -> &[FilePlacement];

    /// Every file nothing placed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// report.refused
    /// ```
    fn refused(&self) -> &[RefusedFile];

    /// Every path the move renamed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// report.moved
    /// ```
    fn moved(&self) -> &[Self::MovedPath];

    /// Every file the move rewrote.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// report.rewritten
    /// ```
    fn rewritten(&self) -> &[Self::RewrittenFile];

    /// Each target folder's index report.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// report.index
    /// ```
    fn index(&self) -> &[Self::Index];

    /// Every target folder a split reported.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// report.reportedTargetFolders
    /// ```
    fn reported_target_folders(&self) -> &[String];

    /// Each index a source folder's index was split into.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// report.splitIndexes
    /// ```
    fn split_indexes(&self) -> &[SplitIndexPlacement];

    /// Every path the move removes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// report.removed
    /// ```
    fn removed(&self) -> &[String];

    /// Every Rust file the move formatted.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// report.formatted
    /// ```
    fn formatted(&self) -> &[String];

    /// Every item the move widened.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// report.widened
    /// ```
    fn widened(&self) -> &[Self::Widened];

    /// The widening line and field counts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// report.widening
    /// ```
    fn widening(&self) -> &Self::Widening;

    /// The commit the move started from,
    /// when it knows one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// report.startCommit
    /// ```
    fn start_commit(&self) -> Option<&str>;

    /// The check the move ran,
    /// when it ran one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// report.check
    /// ```
    fn check(&self) -> Option<&Self::Check>;

    /// The commit the move made,
    /// when it made one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// report.commit
    /// ```
    fn commit(&self) -> Option<&Self::Commit>;

    /// The allow-list report,
    /// when the move changed the allow list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// report.allowList
    /// ```
    fn allow_list(&self) -> Option<&Self::AllowList>;

    /// The published-name list report,
    /// when the move changed it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// report.itemList
    /// ```
    fn item_list(&self) -> Option<&Self::ItemList>;

    /// How many source-root entries the level take moves,
    /// when it takes the level.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// report.levelTake?.entries
    /// ```
    fn level_take(&self) -> Option<usize>;
}
