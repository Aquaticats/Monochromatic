//! What:
//!  Report-view implementations for the shared source-move report records.
//! Why:
//!  The sweep,
//!  file-runner and folder-runner printers read reports through small view traits,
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

/// What:
///  `impl MovedPathView for MovedPath` lets a printer read one moved path through the sweep's view trait.
/// Why:
///  the sweep report printer reads every mover's report through these small view traits,
///  and this record is the shared model type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class MovedPath implements MovedPathView { ... }
/// ```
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

/// What:
///  `impl RewrittenFileView for RewrittenFile` lets a printer read one rewritten file through the view trait.
/// Why:
///  the sweep printer lists each rewritten file and its changed lines through this view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RewrittenFile implements RewrittenFileView { ... }
/// ```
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

/// What:
///  `impl WidenedView for Widened` lets a printer read one widened item through the view trait.
/// Why:
///  the report lists each widened declaration with the file,
///  line and user that reaches it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Widened implements WidenedView { ... }
/// ```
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

/// What:
///  `impl WideningView for WideningSummary` lets a printer read the widening counts through the view trait.
/// Why:
///  the report prints the widened item count,
///  the count outside tests and the widened field bound from one summary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WideningSummary implements WideningView { ... }
/// ```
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

/// What:
///  `impl IndexReportView for IndexReport` lets a printer read one index report through the view trait.
/// Why:
///  the report lists each index's block order,
///  written order and whether the file list was written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class IndexReport implements IndexReportView { ... }
/// ```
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

/// What:
///  `impl AddedAllowLineView for AddedAllowLine` lets a printer read one added allow-list line through the view trait.
/// Why:
///  the allow-list summary prints the line with the files that prove it and where the use stood before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AddedAllowLine implements AddedAllowLineView { ... }
/// ```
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

/// What:
///  `impl RenamedAllowLineView for AllowListRenamedLine` lets a printer read one renamed allow-list line through the view trait.
/// Why:
///  the allow-list summary prints the line's old key and the keys it stands under now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AllowListRenamedLine implements RenamedAllowLineView { ... }
/// ```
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

/// What:
///  `impl AllowListReportView for AllowListReport` lets a printer read the allow-list report through the view trait.
/// Why:
///  the sweep printer lists the allow list's renamed,
///  deleted and added lines without knowing this concrete record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AllowListReport implements AllowListReportView { ... }
/// ```
impl AllowListReportView for AllowListReport {
    /// The type of one added line in this report,
    /// the shared model's own `AddedAllowLine` record.
    type Added = AddedAllowLine;
    /// The type of one renamed line in this report,
    /// the shared model's own `AllowListRenamedLine` record.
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

/// What:
///  `impl ItemListView for ReportItemList` lets a printer read the published-name list part through the view trait.
/// Why:
///  the report prints the list's path,
///  line count and renamed key count from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ReportItemList implements ItemListView { ... }
/// ```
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

/// What:
///  `impl CheckView for MoveCheckReport` lets a printer read the check report through the view trait.
/// Why:
///  the report prints the check command's words and exit code from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class MoveCheckReport implements CheckView { ... }
/// ```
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

/// What:
///  `impl CommitView for MoveCommitReport` lets a printer read the commit report through the view trait.
/// Why:
///  the report prints the commit's message,
///  paths and hash from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class MoveCommitReport implements CommitView { ... }
/// ```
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

/// What:
///  `impl MoveReportView for MoveReport` lets a printer read the whole move report through the view trait.
/// Why:
///  the sweep,
///  file-runner and folder-runner printers read reports through this one view,
///  so they never name the shared model record directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class MoveReport implements MoveReportView { ... }
/// ```
impl MoveReportView for MoveReport {
    /// The report's moved-path type,
    /// the shared model's own `MovedPath` record.
    type MovedPath = MovedPath;
    /// The report's rewritten-file type,
    /// the shared model's own `RewrittenFile` record.
    type RewrittenFile = RewrittenFile;
    /// The report's index type,
    /// the shared model's own `IndexReport` record.
    type Index = IndexReport;
    /// The report's widened-item type,
    /// the shared model's own `Widened` record.
    type Widened = Widened;
    /// The report's widening summary type,
    /// the shared model's own `WideningSummary` record.
    type Widening = WideningSummary;
    /// The report's allow-list type,
    /// the shared model's own `AllowListReport` record.
    type AllowList = AllowListReport;
    /// The report's item-list type,
    /// the shared model's own `ReportItemList` record.
    type ItemList = ReportItemList;
    /// The report's check type,
    /// the shared model's own `MoveCheckReport` record.
    type Check = MoveCheckReport;
    /// The report's commit type,
    /// the shared model's own `MoveCommitReport` record.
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
