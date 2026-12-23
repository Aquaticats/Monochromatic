//! What:
//!  What one every-folder run prints:
//!  every attempted folder with its placements and refusals,
//!  the folders already at their targets,
//!  the unnamed and absent folders,
//!  the folders left and the stop line.
//! Why:
//!  The summary clauses and the run status are read here too,
//!  so no caller decides by counting printed lines.
//!  Captured from `native-move-every-source-folder-printing-the-sweep.ts`.

/// Import the report view traits the printer reads.
use crate::source_move_sweep_report_views::{
    CommitView,
    MoveReportView,
    WidenedView,
    WideningView,
};
/// Import the walk records the printer receives.
use crate::source_move_sweep_walk::{
    AFolderAtItsTarget,
    AttemptedFolder,
    TheStop,
};
/// Import writing for the captured standard streams.
use std::io::Write;

/// One sweep run's printed input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { attempted; missing; left; stops; refusedFolders; already; unnamed; dryRun }
/// ```
pub struct SweepPrintInput<'a, R> {
    /// Every folder this run attempted.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// attempted
    /// ```
    pub attempted: &'a [AttemptedFolder<R>],
    /// The folders the data names that this crate does not hold.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// missing
    /// ```
    pub missing: &'a [String],
    /// The folders no move of this run reached.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// left
    /// ```
    pub left: &'a [String],
    /// The folders this run stopped at.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stops
    /// ```
    pub stops: &'a [TheStop],
    /// The folders a dry run refused.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// refusedFolders
    /// ```
    pub refused_folders: &'a [TheStop],
    /// The folders found already at their targets.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// already
    /// ```
    pub already: &'a [AFolderAtItsTarget],
    /// The standing folders the order never names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// unnamed
    /// ```
    pub unnamed: &'a [String],
    /// Whether the run wrote nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// dryRun
    /// ```
    pub dry_run: bool,
}

/// Prints what the sweep attempted,
/// what it stopped at and what is left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function printSweep({ attempted, missing, left, stops, refusedFolders, already, unnamed, dryRun }): void
/// ```
pub fn print_sweep<R: MoveReportView>(
    input: &SweepPrintInput<'_, R>,
    out: &mut dyn Write,
) -> std::io::Result<()> {
    writeln!(
        out,
        "native-move-every-source-folder: {} every folder the data places, in the order the plan's \"Move order\" gives",
        if input.dry_run {
            "dry run of"
        } else {
            "moved"
        }
    )?;
    for attempt in input.attempted {
        print_one_attempt(attempt, input.dry_run, out)?;
    }
    for at_target in input.already {
        writeln!(
            out,
            "already at its target: {} ({} files)",
            at_target.folder, at_target.files
        )?;
    }
    for folder in input.unnamed {
        writeln!(
            out,
            "UNNAMED {}: the order does not name this folder, and no move visits it",
            folder
        )?;
    }
    for refused in input.refused_folders {
        writeln!(out, "REFUSED {}: {}", refused.folder, refused.message)?;
    }
    for folder in input.missing {
        writeln!(out, "not in this crate: '{}'", folder)?;
    }
    for stop in input.stops {
        writeln!(out, "stopped at '{}': {}", stop.folder, stop.message)?;
    }
    // The folders-left clause, which names the folders only when one is left.
    let left_clause: String = if input.left.is_empty() {
        format!("{} left", input.left.len())
    } else {
        format!("{} left ({})", input.left.len(), input.left.join(", "))
    };
    // The summary's own clauses, each ending as written.
    let clauses: Vec<String> = vec![
        format!(
            "folders: {} {},",
            input.attempted.len(),
            if input.dry_run {
                "read"
            } else {
                "moved"
            }
        ),
        format!("{} refused,", input.refused_folders.len()),
        format!("{} already at their target,", input.already.len()),
        format!("{} not in this crate,", input.missing.len()),
        format!("{left_clause},"),
        format!("{} unnamed", input.unnamed.len()),
    ];
    writeln!(out, "{}", clauses.join(" "))?;
    // Every file this run placed.
    let placed: usize = input
        .attempted
        .iter()
        .map(|attempt| return attempt.report.placements().len())
        .sum();
    // Every file this run refused.
    let refused: usize = input
        .attempted
        .iter()
        .map(|attempt| return attempt.report.refused().len())
        .sum();
    writeln!(out, "placements: {placed} placed, {refused} refused")?;
    return Ok(());
}

/// Prints the folders the run stopped at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function printTheStops({ stops }): void
/// ```
pub fn print_the_stops(
    stops: &[TheStop],
    err: &mut dyn Write,
) -> std::io::Result<()> {
    for stop in stops {
        writeln!(
            err,
            "native-move-every-source-folder: stopped at '{}': {}",
            stop.folder, stop.message
        )?;
    }
    return Ok(());
}

/// Whether the run failed,
/// which is whether it stopped,
/// refused a folder or left one unnamed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRunFailed({ stops, refusedFolders, unnamed }): boolean {
///   return stops.length > 0 || refusedFolders.length > 0 || unnamed.length > 0;
/// }
/// ```
pub fn the_run_failed(
    stops: &[TheStop],
    refused_folders: &[TheStop],
    unnamed: &[String],
) -> bool {
    return !stops.is_empty() || !refused_folders.is_empty() || !unnamed.is_empty();
}

/// Prints one folder's placements,
/// refusals,
/// widenings and commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function printOneAttempt({ attempt, dryRun }): void
/// ```
fn print_one_attempt<R: MoveReportView>(
    attempt: &AttemptedFolder<R>,
    dry_run: bool,
    out: &mut dyn Write,
) -> std::io::Result<()> {
    // What the move answered for this folder.
    let report: &R = &attempt.report;
    // How many files this folder's move placed.
    let placed: usize = report.placements().len();
    // How many files this folder's move refused.
    let refused: usize = report.refused().len();
    writeln!(
        out,
        "{} {}: {placed} placed, {refused} refused",
        if dry_run {
            "would move"
        } else {
            "moved"
        },
        attempt.folder
    )?;
    for placement in report.placements() {
        writeln!(
            out,
            "  {} <- {} ({})",
            placement.target, placement.source, placement.rule
        )?;
    }
    for one_refused in report.refused() {
        writeln!(out, "  REFUSED {}", one_refused.message)?;
    }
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
    if let Some(entries) = report.level_take() {
        writeln!(
            out,
            "  level take: the source root's own level goes, and {entries} entries move up with it"
        )?;
    }
    if let Some(commit) = report.commit() {
        writeln!(
            out,
            "  committed {}: {} paths",
            commit.hash(),
            commit.paths().len()
        )?;
    }
    return Ok(());
}
