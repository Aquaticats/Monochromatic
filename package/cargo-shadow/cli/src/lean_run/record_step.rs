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
/// What:
///     `UnreadTable` says the process table was not read whole,
///     and `unread_table_line` is the line a step prints for what it then kept.
/// Why:
///     The record step prints it once for all its verification directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type UnreadTable, unreadTableLine } from '../lean-proc-scan.ts'
/// ```
use crate::lean_proc_scan::{
    UnreadTable,
    unread_table_line,
};
/// The process scan shared by every verification directory of this pass.
use crate::lean_run_records::RecordScan;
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
    // One refusal for each directory whose due records stayed because the process table was not read.
    let mut unread: Vec<UnreadTable> = Vec::new();
    let roots: Vec<&std::path::Path> = directories.iter().map(PathBuf::as_path).collect();
    let mut scan: RecordScan = RecordScan::new(roots, environment, deadline);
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
            &mut scan,
        );
        removed += outcome.removed;
        bytes += outcome.bytes;
        kept += outcome.kept_in_use;
        if outcome.cut {
            cut += 1;
        }
        // `extend` of an `Option` adds its value when there is one.
        unread.extend(outcome.table_unread);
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
    lines.extend(unread_table_line(
        &unread,
        "verification director(ies) keep every record due for removal",
    ));
    return lines;
}
