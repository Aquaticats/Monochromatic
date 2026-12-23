//! What:
//!  What one single-folder run prints:
//!  its placement lines,
//!  refusals,
//!  widenings,
//!  dry-run split indexes,
//!  renames,
//!  rewrites,
//!  lists,
//!  check and commit.
//! Why:
//!  The folder command is the user-visible single-folder tool and its lines
//!  are part of the CLI compatibility boundary.
//!  Captured from `native-move-source-folder.ts`'s report printer.

/// Import the report view traits the printer reads.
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
/// Import writing for the captured standard output.
use std::io::Write;

/// Prints one source folder's move report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function printReport({ report }): void
/// ```
pub fn print_source_folder_report<R: MoveReportView>(
    report: &R,
    out: &mut dyn Write,
) -> std::io::Result<()> {
    if report.nothing_to_move() {
        writeln!(
            out,
            "native-move-source-folder: nothing moved: every file of src/{} already stands at the whole path its row gives it",
            report.source_folder()
        )?;
        return Ok(());
    }
    writeln!(
        out,
        "native-move-source-folder: {} src/{}",
        if report.dry_run() {
            "dry run of"
        } else {
            "moved"
        },
        report.source_folder()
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
    for reported in report.reported_target_folders() {
        writeln!(out, "  REPORTED {reported}")?;
    }
    for wide in report.widened() {
        writeln!(
            out,
            "widened {}:{} {} to pub(crate): used by {} in {}",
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
        "widened {} lines, {} of them outside tests",
        widening.lines(),
        widening.outside_tests()
    )?;
    writeln!(
        out,
        "widened fields: {} (an upper bound: a field's users are reached through the value of its type, not by a path)",
        widening.fields()
    )?;
    writeln!(
        out,
        "placements: {} placed, {} refused",
        report.placements().len(),
        report.refused().len()
    )?;
    if let Some(entries) = report.level_take() {
        // The source root's first path segment.
        let first_segment: &str = report
            .source_folder()
            .split('/')
            .next()
            .unwrap_or("");
        writeln!(
            out,
            "level take: the source root's own level goes, and {entries} entries of src/{first_segment} move up with it"
        )?;
    }
    if report.dry_run() {
        print_dry_run_parts(report, out)?;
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
    // The formatted Rust files.
    let formatted = report.formatted();
    if !formatted.is_empty() {
        writeln!(
            out,
            "formatted {} Rust files: {}",
            formatted.len(),
            formatted.join(", ")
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
        for renamed in allow_list.renamed() {
            writeln!(
                out,
                "  renamed {} -> {}",
                renamed.from(),
                renamed.to().join(" | ")
            )?;
        }
        for deleted in allow_list.deleted() {
            writeln!(out, "  deleted {deleted}")?;
        }
        for added in allow_list.added() {
            writeln!(
                out,
                "  added {}: used by {}, stood at {}",
                added.line(),
                added.used_by().join(", "),
                added.stood_before().join(", ")
            )?;
        }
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
    for index in report.index() {
        // The index's job sentence, when it has one.
        let job_sentence: &str = index.job_sentence().unwrap_or("none");
        // The uses row joined, when the index has one.
        let uses_row: String = match index.uses_row() {
            Some(row) => row.join(", "),
            None => "none".to_string(),
        };
        writeln!(
            out,
            "index {}: block order {}; written order {}; wrote the list: {}; job sentence: {job_sentence}; uses row: {uses_row}",
            index.path(),
            index.block_order().join(", "),
            index.written_order().join(", "),
            index.wrote_list()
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
        // The commit message's first line.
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

/// Prints the split indexes,
/// removed paths and target folders of a dry run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const split of report.splitIndexes) { ... } for (const path of report.removed) { ... } console.log(`target folders: ${report.targetFolders.join(', ')}`);
/// ```
fn print_dry_run_parts<R: MoveReportView>(
    report: &R,
    out: &mut dyn Write,
) -> std::io::Result<()> {
    for split in report.split_indexes() {
        writeln!(
            out,
            "  index {} <- {} (one index for the target folder {})",
            split.target, split.source, split.target_folder
        )?;
        for line in &split.carried {
            if line.is_empty() {
                continue;
            }
            writeln!(out, "    {line}")?;
        }
        // The re-export line's joined names, or none.
        let names: String = if split.reexported_names.is_empty() {
            "none".to_string()
        } else {
            split.reexported_names.join(", ")
        };
        writeln!(out, "    re-exports: {names}")?;
    }
    for path in report.removed() {
        writeln!(out, "  removed {path}")?;
    }
    writeln!(
        out,
        "target folders: {}",
        report.target_folders().join(", ")
    )?;
    return Ok(());
}
