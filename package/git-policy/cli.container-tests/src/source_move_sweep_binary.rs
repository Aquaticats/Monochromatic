//! What:
//!  Shared helpers for the source-move command binaries:
//!  default crate and repository roots,
//!  the typed missing-integration refusal and process exit formatting.
//! Why:
//!  The concrete source-layout reader,
//!  Git guard and movers are connected by the integrating session,
//!  so a binary built before that connection parses its words and refuses
//!  each unlinked operation by name rather than claiming success.
//!  Captured from the default roots and catch blocks of the three TypeScript
//!  source-move commands.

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

static EMPTY_UNCONNECTED_REPORT: UnconnectedReport = UnconnectedReport;

impl MovedPathView for UnconnectedReport {
    fn from(&self) -> &str {
        return Default::default();
    }

    fn to(&self) -> &str {
        return Default::default();
    }
}

impl RewrittenFileView for UnconnectedReport {
    fn path(&self) -> &str {
        return Default::default();
    }

    fn lines(&self) -> &[usize] {
        return Default::default();
    }
}

impl WidenedView for UnconnectedReport {
    fn file(&self) -> &str {
        return Default::default();
    }

    fn line(&self) -> usize {
        return Default::default();
    }

    fn item(&self) -> &str {
        return Default::default();
    }

    fn used_by(&self) -> &str {
        return Default::default();
    }

    fn folder(&self) -> &str {
        return Default::default();
    }
}

impl WideningView for UnconnectedReport {
    fn lines(&self) -> usize {
        return Default::default();
    }

    fn outside_tests(&self) -> usize {
        return Default::default();
    }

    fn fields(&self) -> usize {
        return Default::default();
    }
}

impl IndexReportView for UnconnectedReport {
    fn path(&self) -> &str {
        return Default::default();
    }

    fn block_order(&self) -> &[String] {
        return Default::default();
    }

    fn written_order(&self) -> &[String] {
        return Default::default();
    }

    fn wrote_list(&self) -> bool {
        return Default::default();
    }

    fn job_sentence(&self) -> Option<&str> {
        return Default::default();
    }

    fn uses_row(&self) -> Option<&[String]> {
        return Default::default();
    }
}

impl AddedAllowLineView for UnconnectedReport {
    fn line(&self) -> &str {
        return Default::default();
    }

    fn used_by(&self) -> &[String] {
        return Default::default();
    }

    fn stood_before(&self) -> &[String] {
        return Default::default();
    }
}

impl RenamedAllowLineView for UnconnectedReport {
    fn from(&self) -> &str {
        return Default::default();
    }

    fn to(&self) -> &[String] {
        return Default::default();
    }
}

impl AllowListReportView for UnconnectedReport {
    type Added = UnconnectedReport;
    type Renamed = UnconnectedReport;

    fn path(&self) -> &str {
        return Default::default();
    }

    fn before_lines(&self) -> usize {
        return Default::default();
    }

    fn after_lines(&self) -> usize {
        return Default::default();
    }

    fn renamed(&self) -> &[Self::Renamed] {
        return Default::default();
    }

    fn deleted(&self) -> &[String] {
        return Default::default();
    }

    fn added(&self) -> &[Self::Added] {
        return Default::default();
    }
}

impl ItemListView for UnconnectedReport {
    fn path(&self) -> &str {
        return Default::default();
    }

    fn lines(&self) -> usize {
        return Default::default();
    }

    fn renamed(&self) -> usize {
        return Default::default();
    }
}

impl CheckView for UnconnectedReport {
    fn command(&self) -> &str {
        return Default::default();
    }

    fn exit_code(&self) -> i32 {
        return Default::default();
    }
}

impl CommitView for UnconnectedReport {
    fn message(&self) -> &str {
        return Default::default();
    }

    fn paths(&self) -> &[String] {
        return Default::default();
    }

    fn hash(&self) -> &str {
        return Default::default();
    }
}

impl MoveReportView for UnconnectedReport {
    type AllowList = UnconnectedReport;
    type Check = UnconnectedReport;
    type Commit = UnconnectedReport;
    type Index = UnconnectedReport;
    type ItemList = UnconnectedReport;
    type MovedPath = UnconnectedReport;
    type RewrittenFile = UnconnectedReport;
    type Widened = UnconnectedReport;
    type Widening = UnconnectedReport;

    fn dry_run(&self) -> bool {
        return Default::default();
    }

    fn nothing_to_move(&self) -> bool {
        return Default::default();
    }

    fn source_folder(&self) -> &str {
        return Default::default();
    }

    fn target_folders(&self) -> &[String] {
        return Default::default();
    }

    fn placements(&self) -> &[crate::source_placement::FilePlacement] {
        return Default::default();
    }

    fn refused(&self) -> &[crate::source_placement::RefusedFile] {
        return Default::default();
    }

    fn moved(&self) -> &[Self::MovedPath] {
        return Default::default();
    }

    fn rewritten(&self) -> &[Self::RewrittenFile] {
        return Default::default();
    }

    fn index(&self) -> &[Self::Index] {
        return Default::default();
    }

    fn reported_target_folders(&self) -> &[String] {
        return Default::default();
    }

    fn split_indexes(&self) -> &[crate::source_placement::SplitIndexPlacement] {
        return Default::default();
    }

    fn removed(&self) -> &[String] {
        return Default::default();
    }

    fn formatted(&self) -> &[String] {
        return Default::default();
    }

    fn widened(&self) -> &[Self::Widened] {
        return Default::default();
    }

    fn widening(&self) -> &Self::Widening {
        return &EMPTY_UNCONNECTED_REPORT;
    }

    fn start_commit(&self) -> Option<&str> {
        return Default::default();
    }

    fn check(&self) -> Option<&Self::Check> {
        return Default::default();
    }

    fn commit(&self) -> Option<&Self::Commit> {
        return Default::default();
    }

    fn allow_list(&self) -> Option<&Self::AllowList> {
        return Default::default();
    }

    fn item_list(&self) -> Option<&Self::ItemList> {
        return Default::default();
    }

    fn level_take(&self) -> Option<usize> {
        return Default::default();
    }
}
