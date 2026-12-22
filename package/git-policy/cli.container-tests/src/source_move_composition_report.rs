//! What:
//!  Report-view implementations for the shared source-move report records.
//! Why:
//!  The sweep,
//!  file-runner and folder-runner printers read reports through small
//!  view traits,
//!  and the concrete composition reports are the shared model records.

/// Import the shared report records.
use crate::source_move_model_report_records::{
    AddedAllowLine,
    AllowListRenamedLine,
    AllowListReport,
    IndexReport,
    MoveCheckReport,
    MoveCommitReport,
    MoveReport,
    MovedPath,
    ReportItemList,
    RewrittenFile,
    Widened,
    WideningSummary,
};
/// Import the report view traits.
use crate::source_move_sweep_report_views::{
    AddedAllowLineView,
    AllowListReportView,
    CheckView,
    CommitView,
    IndexReportView,
    ItemListView,
    MoveReportView,
    MovedPathView,
    RenamedAllowLineView,
    RewrittenFileView,
    WidenedView,
    WideningView,
};

impl MovedPathView for MovedPath {
    /// The path before the move.
    fn from(&self) -> &str {
        return self.from.as_str();
    }

    /// The path after the move.
    fn to(&self) -> &str {
        return self.to.as_str();
    }
}

impl RewrittenFileView for RewrittenFile {
    /// The rewritten file's path.
    fn path(&self) -> &str {
        return self.path.as_str();
    }

    /// The changed one-based line numbers.
    fn lines(&self) -> &[usize] {
        return self.lines.as_slice();
    }
}

impl WidenedView for Widened {
    /// The declaring file before the move.
    fn file(&self) -> &str {
        return self.file.as_str();
    }

    /// The declaration's one-based line.
    fn line(&self) -> usize {
        return self.line;
    }

    /// The widened item's name.
    fn item(&self) -> &str {
        return self.item.as_str();
    }

    /// The user that reaches the item.
    fn used_by(&self) -> &str {
        return self.used_by.as_str();
    }

    /// The folder the user stands in.
    fn folder(&self) -> &str {
        return self.folder.as_str();
    }
}

impl WideningView for WideningSummary {
    /// How many items the move widened.
    fn lines(&self) -> usize {
        return self.lines;
    }

    /// How many widened items stand outside tests.
    fn outside_tests(&self) -> usize {
        return self.outside_tests;
    }

    /// The upper bound of widened fields.
    fn fields(&self) -> usize {
        return self.fields;
    }
}

impl IndexReportView for IndexReport {
    /// The index file's path.
    fn path(&self) -> &str {
        return self.path.as_str();
    }

    /// The target tree block's file order.
    fn block_order(&self) -> &[String] {
        return self.block_order.as_slice();
    }

    /// The order the index lists its files in.
    fn written_order(&self) -> &[String] {
        return self.written_order.as_slice();
    }

    /// Whether the move wrote the file list.
    fn wrote_list(&self) -> bool {
        return self.wrote_list;
    }

    /// The folder's job sentence,
    /// when one exists.
    fn job_sentence(&self) -> Option<&str> {
        return self.job_sentence.as_deref();
    }

    /// The block's uses row,
    /// when one exists.
    fn uses_row(&self) -> Option<&[String]> {
        return self.uses_row.as_deref();
    }
}

impl AddedAllowLineView for AddedAllowLine {
    /// The line as it now stands.
    fn line(&self) -> &str {
        return self.line.as_str();
    }

    /// The files that make the use.
    fn used_by(&self) -> &[String] {
        return self.used_by.as_slice();
    }

    /// Where the same use stood before the move.
    fn stood_before(&self) -> &[String] {
        return self.stood_before.as_slice();
    }
}

impl RenamedAllowLineView for AllowListRenamedLine {
    /// The old key.
    fn from(&self) -> &str {
        return self.from.as_str();
    }

    /// The keys it stands under now.
    fn to(&self) -> &[String] {
        return self.to.as_slice();
    }
}

impl AllowListReportView for AllowListReport {
    type Added = AddedAllowLine;
    type Renamed = AllowListRenamedLine;

    /// The allow-list path.
    fn path(&self) -> &str {
        return self.path.as_str();
    }

    /// The line count before the move.
    fn before_lines(&self) -> usize {
        return self.before_lines;
    }

    /// The line count after the move.
    fn after_lines(&self) -> usize {
        return self.after_lines;
    }

    /// Each renamed line.
    fn renamed(&self) -> &[Self::Renamed] {
        return self.renamed.as_slice();
    }

    /// Each deleted line.
    fn deleted(&self) -> &[String] {
        return self.deleted.as_slice();
    }

    /// Each added line.
    fn added(&self) -> &[Self::Added] {
        return self.added.as_slice();
    }
}

impl ItemListView for ReportItemList {
    /// The published-name list path.
    fn path(&self) -> &str {
        return self.path.as_str();
    }

    /// The list line count.
    fn lines(&self) -> usize {
        return self.lines;
    }

    /// How many keys the move renamed.
    fn renamed(&self) -> usize {
        return self.renamed;
    }
}

impl CheckView for MoveCheckReport {
    /// The check command's words.
    fn command(&self) -> &str {
        return self.command.as_str();
    }

    /// The check command's exit status.
    fn exit_code(&self) -> i32 {
        return self.exit_code;
    }
}

impl CommitView for MoveCommitReport {
    /// The commit message.
    fn message(&self) -> &str {
        return self.message.as_str();
    }

    /// The pathspecs the commit names.
    fn paths(&self) -> &[String] {
        return self.paths.as_slice();
    }

    /// The commit hash the wrapper answered.
    fn hash(&self) -> &str {
        return self.hash.as_str();
    }
}

impl MoveReportView for MoveReport {
    type MovedPath = MovedPath;
    type RewrittenFile = RewrittenFile;
    type Index = IndexReport;
    type Widened = Widened;
    type Widening = WideningSummary;
    type AllowList = AllowListReport;
    type ItemList = ReportItemList;
    type Check = MoveCheckReport;
    type Commit = MoveCommitReport;

    /// Whether this was a dry run.
    fn dry_run(&self) -> bool {
        return self.dry_run;
    }

    /// Whether every file already stood at its target.
    fn nothing_to_move(&self) -> bool {
        return self.nothing_to_move;
    }

    /// The source folder's path under `src/`.
    fn source_folder(&self) -> &str {
        return self.source_folder.as_str();
    }

    /// The target folders the moved files went to.
    fn target_folders(&self) -> &[String] {
        return self.target_folders.as_slice();
    }

    /// Every placed file with its rule.
    fn placements(&self) -> &[crate::source_placement::FilePlacement] {
        return self.placements.as_slice();
    }

    /// Every file nothing placed.
    fn refused(&self) -> &[crate::source_placement::RefusedFile] {
        return self.refused.as_slice();
    }

    /// Every path the move renamed.
    fn moved(&self) -> &[Self::MovedPath] {
        return self.moved.as_slice();
    }

    /// Every file whose text the move rewrote.
    fn rewritten(&self) -> &[Self::RewrittenFile] {
        return self.rewritten.as_slice();
    }

    /// Each target folder's index report.
    fn index(&self) -> &[Self::Index] {
        return self.index.as_slice();
    }

    /// The target folders a split reported.
    fn reported_target_folders(&self) -> &[String] {
        return self.reported_target_folders.as_slice();
    }

    /// Each split index with its paths and lines.
    fn split_indexes(&self) -> &[crate::source_placement::SplitIndexPlacement] {
        return self.split_indexes.as_slice();
    }

    /// Every path the move removed.
    fn removed(&self) -> &[String] {
        return self.removed.as_slice();
    }

    /// Every Rust file the move formatted.
    fn formatted(&self) -> &[String] {
        return self.formatted.as_slice();
    }

    /// Every item the move widened.
    fn widened(&self) -> &[Self::Widened] {
        return self.widened.as_slice();
    }

    /// The widening counts.
    fn widening(&self) -> &Self::Widening {
        return &self.widening;
    }

    /// The commit the move started from.
    fn start_commit(&self) -> Option<&str> {
        return self.start_commit.as_deref();
    }

    /// The check the move ran.
    fn check(&self) -> Option<&Self::Check> {
        return self.check.as_ref();
    }

    /// The commit the move made.
    fn commit(&self) -> Option<&Self::Commit> {
        return self.commit.as_ref();
    }

    /// The allow-list report,
    /// when one exists.
    fn allow_list(&self) -> Option<&Self::AllowList> {
        return self.allow_list.as_ref();
    }

    /// The published-name list report,
    /// when one exists.
    fn item_list(&self) -> Option<&Self::ItemList> {
        return self.item_list.as_ref();
    }

    /// How many source-root entries the level take moves.
    fn level_take(&self) -> Option<usize> {
        return self.level_take.as_ref().map(|take| return take.entries);
    }
}
