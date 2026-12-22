//! What:
//!  What one file-keyed run prints:
//!  every folder it moved files out of,
//!  each rename,
//!  rewrite,
//!  format,
//!  index,
//!  list,
//!  check and commit,
//!  and the clause for a run that moved nothing.
//! Why:
//!  The file runner's report is its user-visible result,
//!  including the dry-run target folders and widening counts.
//!  Captured from `native-move-source-file-printing-a-runs-report.ts`.

/// Import the report view traits the printer reads.
use crate::source_move_sweep_report_views::{
    AllowListReportView,
    CheckView,
    CommitView,
    IndexReportView,
    ItemListView,
    MoveReportView,
    MovedPathView,
    RewrittenFileView,
    WidenedView,
    WideningView,
};
/// Import writing for the captured standard output.
use std::io::Write;

/// One folder this run moved files out of and its report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { readonly folder: string; readonly report: MoveReport }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MovedFolderReport<R> {
    /// The source folder's path under `src/`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// attempt.folder
    /// ```
    pub folder: String,
    /// What the folder's move answered.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// attempt.report
    /// ```
    pub report: R,
}

/// Prints every folder a run moved something out of and every folder already
/// at its target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function printReport({ moved, nothingToMove, dryRun }): void
/// ```
pub fn print_source_file_report<R: MoveReportView>(
    moved: &[MovedFolderReport<R>],
    nothing_to_move: &[String],
    dry_run: bool,
    out: &mut dyn Write,
) -> std::io::Result<()> {
    if moved.is_empty() {
        writeln!(
            out,
            "native-move-source-file: nothing moved: {}",
            nothing_moved_clause(nothing_to_move)
        )?;
        return Ok(());
    }
    for attempt in moved {
        print_one_folders_report(attempt, dry_run, out)?;
    }
    for folder in nothing_to_move {
        writeln!(out, "already at its target: src/{folder}")?;
    }
    return Ok(());
}

/// The clause a run prints after "nothing moved:".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nothingMovedClause({ nothingToMove }): string
/// ```
fn nothing_moved_clause(nothing_to_move: &[String]) -> String {
    if nothing_to_move.is_empty() {
        return "the source root holds no folder of Rust files".to_string();
    }
    // The folders the clause names.
    let folders: String = if nothing_to_move.len() == 1 {
        format!("the folder '{}'", nothing_to_move[0])
    } else {
        format!("{} folders", nothing_to_move.len())
    };
    return format!("every file of {folders} stands in the folder its row names");
}

/// Prints one folder's placements and its real or dry-run steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function printOneFoldersReport({ attempt, dryRun }): void
/// ```
fn print_one_folders_report<R: MoveReportView>(
    attempt: &MovedFolderReport<R>,
    dry_run: bool,
    out: &mut dyn Write,
) -> std::io::Result<()> {
    // What the move answered for this folder.
    let report: &R = &attempt.report;
    writeln!(
        out,
        "{} {} files out of src/{}",
        if dry_run {
            "would move"
        } else {
            "moved"
        },
        report.placements().len(),
        attempt.folder
    )?;
    for placement in report.placements() {
        writeln!(
            out,
            "  {} <- {} ({})",
            placement.target, placement.source, placement.rule
        )?;
    }
    for refused in report.refused() {
        writeln!(out, "  REFUSED {}", refused.message)?;
    }
    if dry_run {
        print_a_dry_run(report, out)?;
        return Ok(());
    }
    for moved in report.moved() {
        writeln!(out, "renamed {} -> {}", moved.from(), moved.to())?;
    }
    for written in report.rewritten() {
        writeln!(
            out,
            "rewrote {}: line {}",
            written.path(),
            written
                .lines()
                .iter()
                .map(|line| return line.to_string())
                .collect::<Vec<String>>()
                .join(", ")
        )?;
    }
    // The Rust files this folder's move formatted.
    let formatted = report.formatted();
    if !formatted.is_empty() {
        writeln!(
            out,
            "formatted {} Rust files: {}",
            formatted.len(),
            formatted.join(", ")
        )?;
    }
    for index in report.index() {
        // The index's own job sentence, when it has one.
        let job_sentence: &str = index.job_sentence().unwrap_or("none");
        // The folders the index's `uses/` row names, when it has one.
        let uses_row: String = match index.uses_row() {
            Some(row) => row.join(", "),
            None => "none".to_string(),
        };
        writeln!(
            out,
            "index {}: written order {}; job sentence: {job_sentence}; uses row: {uses_row}",
            index.path(),
            index.written_order().join(", ")
        )?;
    }
    if let Some(allow_list) = report.allow_list() {
        writeln!(
            out,
            "allow list {}: {} -> {} lines",
            allow_list.path(),
            allow_list.before_lines(),
            allow_list.after_lines()
        )?;
    }
    if let Some(item_list) = report.item_list() {
        writeln!(
            out,
            "published-name list {}: {} lines, {} keys renamed",
            item_list.path(),
            item_list.lines(),
            item_list.renamed()
        )?;
    }
    if let Some(check) = report.check() {
        writeln!(
            out,
            "check '{}' exited {}",
            check.command(),
            check.exit_code()
        )?;
    }
    if let Some(commit) = report.commit() {
        // The first line of the commit message.
        let first_line: &str = commit.message().split('\n').next().unwrap_or("");
        writeln!(
            out,
            "committed {} on top of {}: {} paths, message '{}'",
            commit.hash(),
            report.start_commit().unwrap_or("nothing"),
            commit.paths().len(),
            first_line
        )?;
    }
    return Ok(());
}

/// Prints what a dry run would do with one folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function printADryRun({ report }): void
/// ```
fn print_a_dry_run<R: MoveReportView>(
    report: &R,
    out: &mut dyn Write,
) -> std::io::Result<()> {
    for wide in report.widened() {
        writeln!(
            out,
            "  widened {}:{} {} to pub(crate): used by {} in {}",
            wide.file(),
            wide.line(),
            wide.item(),
            wide.used_by(),
            wide.folder()
        )?;
    }
    // The widening counts.
    let widening = report.widening();
    writeln!(
        out,
        "  widened {} lines, {} of them outside tests",
        widening.lines(),
        widening.outside_tests()
    )?;
    writeln!(
        out,
        "  widened fields: {} (an upper bound: a field's users are reached through the value of its type, not by a path)",
        widening.fields()
    )?;
    writeln!(
        out,
        "  target folders: {}",
        report.target_folders().join(", ")
    )?;
    return Ok(());
}
