//! What:
//! Mechanism D's step of a lean run:
//! the retention of run records over the verification directories the checkouts name.
//! Why:
//! Each removal's proof is the scan of every process and each removal streams its own line,
//! and both are stated once here rather than in the run's order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runRecords(directories: string[], dryRun: boolean, deadline: Deadline, env: GuardEnvironment): string[]
//! ```

/// The names this file uses from `crate::lean_guard`.
use crate::lean_guard::GuardEnvironment;
/// The run's deadline.
use crate::lean_identity::Deadline;
/// The numbers of the retention.
use crate::lean_policy::{
    RECORD_CAP_BYTES,
    RECORD_PROTECT_SECONDS,
    RECORD_RETENTION_SECONDS,
};
/// The one call that applies the retention to a directory.
use crate::lean_run_records_glue::sweep_records_directory;
/// The figures a summary line shows.
use crate::lean_run_report::gib;
/// The borrowed and owned path types the directories are named by.
use std::path::PathBuf;

/// What:
/// `pub fn run_records(directories: &[PathBuf], dry_run: bool, deadline: &Deadline, environment: &GuardEnvironment) -> Vec<String>`
/// applies the run-record retention to each verification directory.
/// Why:
/// Mechanism D.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runRecords(directories: string[], dryRun: boolean, deadline: Deadline, env: GuardEnvironment): string[]
/// ```
pub fn run_records(
    directories: &[PathBuf],
    dry_run: bool,
    deadline: &Deadline,
    environment: &GuardEnvironment,
) -> Vec<String> {
    let (mut removed, mut bytes, mut kept): (usize, u64, usize) = (0, 0, 0);
    // What: `cut` counts the directories whose scan the deadline stopped, in which nothing was removed.
    // Why: the summary has to say why a directory's records all stayed, or a pass that removed nothing reads as one with nothing to
    // do.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let cut = 0;
    // ```
    let mut cut: usize = 0;
    for directory in directories {
        if deadline.passed() {
            break;
        }
        let outcome = sweep_records_directory(
            directory,
            dry_run,
            deadline,
            environment,
            RECORD_RETENTION_SECONDS,
            RECORD_CAP_BYTES,
            RECORD_PROTECT_SECONDS,
        );
        removed += outcome.removed;
        bytes += outcome.bytes;
        kept += outcome.kept_in_use;
        if outcome.cut {
            cut += 1;
        }
    }
    let verb: &str = if dry_run { "would remove" } else { "removed" };
    let mut lines: Vec<String> = vec![format!(
        "run records: {} verification directories read; {verb} {removed} records ({}); kept in use {kept}",
        directories.len(),
        gib(bytes)
    )];
    // What: one line names the directories the scan the removals rest on did not finish.
    // Why: nothing in such a directory was removed, so the count above is not the count of what was judged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (cut > 0) lines.push(`  the deadline passed while scanning the processes of ${cut} verification director${cut === 1 ? 'y' : 'ies'}, so none of the records there was removed`);
    // ```
    if cut > 0 {
        lines.push(format!(
            "  the deadline passed while scanning the processes of {cut} verification director{}, so none of the records there was removed",
            if cut == 1 { "y" } else { "ies" }
        ));
    }
    return lines;
}
