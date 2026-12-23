//! What:
//!  Shared helpers for the source-move command binaries:
//!  default crate and repository roots,
//!  the typed missing-integration refusal and process exit formatting.
//! Why:
//!  The concrete source-layout reader,
//!  Git guard and movers are connected by the integrating session,
//!  so a binary built before that connection parses its words and refuses
//!  each unlinked operation by name rather than claiming success.
//!  Captured from the default roots and catch blocks of the three TypeScript source-move commands.

/// Import the boundary failure type.
use crate::source_move_sweep_failure::SweepFailure;
/// Import the runner outcome record.
use crate::source_move_sweep_file_runner::RunnerOutcome;
/// Import the option defaults record.
use crate::source_move_sweep_options::WordDefaults;
/// Import the report view traits for the never-returned report type.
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
/// Import writing for standard output and standard error.
use std::io::Write;
/// Import paths for the default roots.
use std::path::PathBuf;
/// Import process exit status.
use std::process::ExitCode;

/// The default crate and repository roots of a source-move binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const crateRoot = resolve(import.meta.dirname, '..');
/// const repositoryRoot = resolve(crateRoot, '..', '..', '..');
/// ```
pub fn word_defaults() -> WordDefaults {
    // The crate root beside this container-tests package.
    let crate_root_path: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("cli");
    // The repository root above the crate root.
    let repository_root_path: PathBuf = crate_root_path
        .join("..")
        .join("..")
        .join("..");
    return WordDefaults {
        crate_root: crate_root_path.to_string_lossy().into_owned(),
        repository_root: repository_root_path.to_string_lossy().into_owned(),
    };
}

/// The refusal one unlinked operation returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(`the concrete ${operation} is not connected in this binary`)
/// ```
pub fn unconnected(operation: &str) -> SweepFailure {
    return SweepFailure::Other(format!(
        "the concrete {operation} is not connected in this binary"
    ));
}

/// Print one runner outcome and answer its process exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(outcome.stdout); process.stderr.write(outcome.stderr); process.exitCode = outcome.status;
/// ```
pub fn finish_outcome(outcome: &RunnerOutcome) -> ExitCode {
    // Writing standard output and ending non-zero when a stream fails.
    if let Err(_error) = std::io::stdout().write_all(outcome.stdout.as_bytes()) {
        return ExitCode::from(1);
    }
    if let Err(_error) = std::io::stderr().write_all(outcome.stderr.as_bytes()) {
        return ExitCode::from(1);
    }
    return match u8::try_from(outcome.status) {
        Ok(code) => ExitCode::from(code),
        Err(_error) => ExitCode::from(1),
    };
}

/// Print one propagated failure with the command prefix and answer status one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.error(`${program}: ${error.message}`); process.exitCode = 1;
/// ```
pub fn finish_failure(
    program: &str,
    error: &SweepFailure,
) -> ExitCode {
    let line: String = format!("{program}: {}\n", error.message());
    if let Err(_error) = std::io::stderr().write_all(line.as_bytes()) {
        return ExitCode::from(1);
    }
    return ExitCode::from(1);
}

/// A report type that no unlinked callback ever produces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// never
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnconnectedReport;

/// What:
///  The one empty placeholder report the `widening` answer lends out,
///  since that view answers a reference and no callback produced a real one.
/// Why:
///  a printed unlinked report reads widening totals from a reference that must stand somewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EMPTY_UNCONNECTED_REPORT = {};
/// ```
static EMPTY_UNCONNECTED_REPORT: UnconnectedReport = UnconnectedReport;

/// What:
///  `impl MovedPathView for UnconnectedReport` lets the empty placeholder report answer the moved-path view with empty values.
/// Why:
///  the sweep printer reads every callback's report through these view traits,
///  and an unlinked callback answers this placeholder so the types still line up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class UnconnectedReport implements MovedPathView { ... }
/// ```
impl MovedPathView for UnconnectedReport {
    /// Answers the old end of a moved path as empty text,
    /// because this placeholder holds no path.
    fn from(&self) -> &str {
        return Default::default();
    }

    /// Answers the new end of a moved path as empty text,
    /// because this placeholder holds no path.
    fn to(&self) -> &str {
        return Default::default();
    }
}

/// What:
///  `impl RewrittenFileView for UnconnectedReport` lets the empty placeholder report answer the rewritten-file view with empty values.
/// Why:
///  the sweep printer reads every callback's report through these view traits,
///  and an unlinked callback answers this placeholder so the types still line up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class UnconnectedReport implements RewrittenFileView { ... }
/// ```
impl RewrittenFileView for UnconnectedReport {
    /// Answers the rewritten file's path as empty text,
    /// because this placeholder rewrote no file.
    fn path(&self) -> &str {
        return Default::default();
    }

    /// Answers the changed line numbers as an empty slice,
    /// because this placeholder rewrote no file.
    fn lines(&self) -> &[usize] {
        return Default::default();
    }
}

/// What:
///  `impl WidenedView for UnconnectedReport` lets the empty placeholder report answer the widened-item view with empty values.
/// Why:
///  the sweep printer reads every callback's report through these view traits,
///  and an unlinked callback answers this placeholder so the types still line up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class UnconnectedReport implements WidenedView { ... }
/// ```
impl WidenedView for UnconnectedReport {
    /// Answers the declaring file as empty text,
    /// because this placeholder widened no item.
    fn file(&self) -> &str {
        return Default::default();
    }

    /// Answers the declaration's line as zero,
    /// because this placeholder widened no item.
    fn line(&self) -> usize {
        return Default::default();
    }

    /// Answers the widened item's name as empty text,
    /// because this placeholder widened no item.
    fn item(&self) -> &str {
        return Default::default();
    }

    /// Answers the user that reaches the item as empty text,
    /// because this placeholder widened no item.
    fn used_by(&self) -> &str {
        return Default::default();
    }

    /// Answers the folder the user stands in as empty text,
    /// because this placeholder widened no item.
    fn folder(&self) -> &str {
        return Default::default();
    }
}

/// What:
///  `impl WideningView for UnconnectedReport` lets the empty placeholder report answer the widening-summary view with empty values.
/// Why:
///  the sweep printer reads every callback's report through these view traits,
///  and an unlinked callback answers this placeholder so the types still line up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class UnconnectedReport implements WideningView { ... }
/// ```
impl WideningView for UnconnectedReport {
    /// Answers the widened item count as zero,
    /// because this placeholder widened nothing.
    fn lines(&self) -> usize {
        return Default::default();
    }

    /// Answers the count of widened items outside tests as zero,
    /// because this placeholder widened nothing.
    fn outside_tests(&self) -> usize {
        return Default::default();
    }

    /// Answers the widened field bound as zero,
    /// because this placeholder widened nothing.
    fn fields(&self) -> usize {
        return Default::default();
    }
}

/// What:
///  `impl IndexReportView for UnconnectedReport` lets the empty placeholder report answer the index-report view with empty values.
/// Why:
///  the sweep printer reads every callback's report through these view traits,
///  and an unlinked callback answers this placeholder so the types still line up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class UnconnectedReport implements IndexReportView { ... }
/// ```
impl IndexReportView for UnconnectedReport {
    /// Answers the index file's path as empty text,
    /// because this placeholder wrote no index.
    fn path(&self) -> &str {
        return Default::default();
    }

    /// Answers the target block's file order as an empty slice,
    /// because this placeholder wrote no index.
    fn block_order(&self) -> &[String] {
        return Default::default();
    }

    /// Answers the order the index lists its files in as an empty slice,
    /// because this placeholder wrote no index.
    fn written_order(&self) -> &[String] {
        return Default::default();
    }

    /// Answers whether the move wrote the file list as false,
    /// because this placeholder wrote no index.
    fn wrote_list(&self) -> bool {
        return Default::default();
    }

    /// Answers the folder's job sentence as absent,
    /// because this placeholder wrote no index.
    fn job_sentence(&self) -> Option<&str> {
        return Default::default();
    }

    /// Answers the block's uses row as absent,
    /// because this placeholder wrote no index.
    fn uses_row(&self) -> Option<&[String]> {
        return Default::default();
    }
}

/// What:
///  `impl AddedAllowLineView for UnconnectedReport` lets the two-mover printer read an added allow-list line that does not exist here.
/// Why:
///  the sweep printer reads every callback's report through these view traits,
///  and an unlinked callback answers this placeholder so the types still line up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class UnconnectedReport implements AddedAllowLineView { ... }
/// ```
impl AddedAllowLineView for UnconnectedReport {
    /// Answers the added allow-list line as empty text,
    /// because this placeholder added no line.
    fn line(&self) -> &str {
        return Default::default();
    }

    /// Answers the files that prove the added line as an empty slice,
    /// because this placeholder added no line.
    fn used_by(&self) -> &[String] {
        return Default::default();
    }

    /// Answers where the use stood before the move as an empty slice,
    /// because this placeholder added no line.
    fn stood_before(&self) -> &[String] {
        return Default::default();
    }
}

/// What:
///  `impl RenamedAllowLineView for UnconnectedReport` lets the two-mover printer read a renamed allow-list line that does not exist here.
/// Why:
///  the sweep printer reads every callback's report through these view traits,
///  and an unlinked callback answers this placeholder so the types still line up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class UnconnectedReport implements RenamedAllowLineView { ... }
/// ```
impl RenamedAllowLineView for UnconnectedReport {
    /// Answers the renamed line's old key as empty text,
    /// because this placeholder renamed no line.
    fn from(&self) -> &str {
        return Default::default();
    }

    /// Answers the keys the line stands under now as an empty slice,
    /// because this placeholder renamed no line.
    fn to(&self) -> &[String] {
        return Default::default();
    }
}

/// What:
///  `impl AllowListReportView for UnconnectedReport` lets the printer read an empty allow-list report where no callback linked one.
/// Why:
///  the sweep printer reads every callback's report through these view traits,
///  and an unlinked callback answers this placeholder so the types still line up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class UnconnectedReport implements AllowListReportView { ... }
/// ```
impl AllowListReportView for UnconnectedReport {
    /// Answers the added-line type as this same placeholder,
    /// since no real added line is held.
    type Added = UnconnectedReport;
    /// Answers the renamed-line type as this same placeholder,
    /// since no real renamed line is held.
    type Renamed = UnconnectedReport;

    /// Answers the allow-list path as empty text,
    /// because no proof ran for this placeholder.
    fn path(&self) -> &str {
        return Default::default();
    }

    /// Answers the line count before the move as zero,
    /// because no proof ran for this placeholder.
    fn before_lines(&self) -> usize {
        return Default::default();
    }

    /// Answers the line count after the move as zero,
    /// because no proof ran for this placeholder.
    fn after_lines(&self) -> usize {
        return Default::default();
    }

    /// Answers each renamed line as an empty slice,
    /// because no proof ran for this placeholder.
    fn renamed(&self) -> &[Self::Renamed] {
        return Default::default();
    }

    /// Answers each deleted line as an empty slice,
    /// because no proof ran for this placeholder.
    fn deleted(&self) -> &[String] {
        return Default::default();
    }

    /// Answers each added line as an empty slice,
    /// because no proof ran for this placeholder.
    fn added(&self) -> &[Self::Added] {
        return Default::default();
    }
}

/// What:
///  `impl ItemListView for UnconnectedReport` lets the printer read an empty published-name list report where no callback linked one.
/// Why:
///  the sweep printer reads every callback's report through these view traits,
///  and an unlinked callback answers this placeholder so the types still line up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class UnconnectedReport implements ItemListView { ... }
/// ```
impl ItemListView for UnconnectedReport {
    /// Answers the published-name list path as empty text,
    /// because no proof ran for this placeholder.
    fn path(&self) -> &str {
        return Default::default();
    }

    /// Answers the list line count as zero,
    /// because no proof ran for this placeholder.
    fn lines(&self) -> usize {
        return Default::default();
    }

    /// Answers how many keys the move renamed as zero,
    /// because no proof ran for this placeholder.
    fn renamed(&self) -> usize {
        return Default::default();
    }
}

/// What:
///  `impl CheckView for UnconnectedReport` lets the printer read an empty check report where no callback linked one.
/// Why:
///  the sweep printer reads every callback's report through these view traits,
///  and an unlinked callback answers this placeholder so the types still line up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class UnconnectedReport implements CheckView { ... }
/// ```
impl CheckView for UnconnectedReport {
    /// Answers the check command's words as empty text,
    /// because no check ran for this placeholder.
    fn command(&self) -> &str {
        return Default::default();
    }

    /// Answers the check command's exit status as zero,
    /// because no check ran for this placeholder.
    fn exit_code(&self) -> i32 {
        return Default::default();
    }
}

/// What:
///  `impl CommitView for UnconnectedReport` lets the printer read an empty commit report where no callback linked one.
/// Why:
///  the sweep printer reads every callback's report through these view traits,
///  and an unlinked callback answers this placeholder so the types still line up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class UnconnectedReport implements CommitView { ... }
/// ```
impl CommitView for UnconnectedReport {
    /// Answers the commit message as empty text,
    /// because no commit ran for this placeholder.
    fn message(&self) -> &str {
        return Default::default();
    }

    /// Answers the pathspecs the commit names as an empty slice,
    /// because no commit ran for this placeholder.
    fn paths(&self) -> &[String] {
        return Default::default();
    }

    /// Answers the commit hash as empty text,
    /// because no commit ran for this placeholder.
    fn hash(&self) -> &str {
        return Default::default();
    }
}

/// What:
///  `impl MoveReportView for UnconnectedReport` lets the printer read the empty report an unlinked sweep callback leaves behind.
/// Why:
///  the sweep printer reads every callback's report through these view traits,
///  and an unlinked callback answers this placeholder so the types still line up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class UnconnectedReport implements MoveReportView { ... }
/// ```
impl MoveReportView for UnconnectedReport {
    /// Answers the allow-list type as this same placeholder,
    /// since no real allow-list report is held.
    type AllowList = UnconnectedReport;
    /// Answers the check type as this same placeholder,
    /// since no real check report is held.
    type Check = UnconnectedReport;
    /// Answers the commit type as this same placeholder,
    /// since no real commit report is held.
    type Commit = UnconnectedReport;
    /// Answers the index type as this same placeholder,
    /// since no real index report is held.
    type Index = UnconnectedReport;
    /// Answers the item-list type as this same placeholder,
    /// since no real item-list report is held.
    type ItemList = UnconnectedReport;
    /// Answers the moved-path type as this same placeholder,
    /// since no real moved path is held.
    type MovedPath = UnconnectedReport;
    /// Answers the rewritten-file type as this same placeholder,
    /// since no real rewritten file is held.
    type RewrittenFile = UnconnectedReport;
    /// Answers the widened-item type as this same placeholder,
    /// since no real widened item is held.
    type Widened = UnconnectedReport;
    /// Answers the widening-summary type as this same placeholder,
    /// since no real widening summary is held.
    type Widening = UnconnectedReport;

    /// Answers whether this was a dry run as false,
    /// because this placeholder has no run behind it.
    fn dry_run(&self) -> bool {
        return Default::default();
    }

    /// Answers whether every file already stood at its target as false,
    /// because this placeholder has no run behind it.
    fn nothing_to_move(&self) -> bool {
        return Default::default();
    }

    /// Answers the source folder's path under `src/` as empty text,
    /// because this placeholder has no run behind it.
    fn source_folder(&self) -> &str {
        return Default::default();
    }

    /// Answers the target folders the moved files went to as an empty slice,
    /// because this placeholder has no run behind it.
    fn target_folders(&self) -> &[String] {
        return Default::default();
    }

    /// Answers the placement records as an empty slice,
    /// because this placeholder has no run behind it.
    fn placements(&self) -> &[crate::source_placement::FilePlacement] {
        return Default::default();
    }

    /// Answers the refused files as an empty slice,
    /// because this placeholder has no run behind it.
    fn refused(&self) -> &[crate::source_placement::RefusedFile] {
        return Default::default();
    }

    /// Answers the moved paths as an empty slice,
    /// because this placeholder has no run behind it.
    fn moved(&self) -> &[Self::MovedPath] {
        return Default::default();
    }

    /// Answers the rewritten files as an empty slice,
    /// because this placeholder has no run behind it.
    fn rewritten(&self) -> &[Self::RewrittenFile] {
        return Default::default();
    }

    /// Answers the index reports as an empty slice,
    /// because this placeholder has no run behind it.
    fn index(&self) -> &[Self::Index] {
        return Default::default();
    }

    /// Answers the reported target folders as an empty slice,
    /// because this placeholder has no run behind it.
    fn reported_target_folders(&self) -> &[String] {
        return Default::default();
    }

    /// Answers the split indexes as an empty slice,
    /// because this placeholder has no run behind it.
    fn split_indexes(&self) -> &[crate::source_placement::SplitIndexPlacement] {
        return Default::default();
    }

    /// Answers the removed paths as an empty slice,
    /// because this placeholder has no run behind it.
    fn removed(&self) -> &[String] {
        return Default::default();
    }

    /// Answers the formatted files as an empty slice,
    /// because this placeholder has no run behind it.
    fn formatted(&self) -> &[String] {
        return Default::default();
    }

    /// Answers the widened items as an empty slice,
    /// because this placeholder has no run behind it.
    fn widened(&self) -> &[Self::Widened] {
        return Default::default();
    }

    /// Answers the widening summary as this same empty placeholder,
    /// because nothing was widened.
    fn widening(&self) -> &Self::Widening {
        return &EMPTY_UNCONNECTED_REPORT;
    }

    /// Answers the starting commit as absent,
    /// because this placeholder has no run behind it.
    fn start_commit(&self) -> Option<&str> {
        return Default::default();
    }

    /// Answers the check report as absent,
    /// because this placeholder has no run behind it.
    fn check(&self) -> Option<&Self::Check> {
        return Default::default();
    }

    /// Answers the commit report as absent,
    /// because this placeholder has no run behind it.
    fn commit(&self) -> Option<&Self::Commit> {
        return Default::default();
    }

    /// Answers the allow-list report as absent,
    /// because this placeholder has no run behind it.
    fn allow_list(&self) -> Option<&Self::AllowList> {
        return Default::default();
    }

    /// Answers the item-list report as absent,
    /// because this placeholder has no run behind it.
    fn item_list(&self) -> Option<&Self::ItemList> {
        return Default::default();
    }

    /// Answers how many entries the level take moved as absent,
    /// because this placeholder has no run behind it.
    fn level_take(&self) -> Option<usize> {
        return Default::default();
    }
}
