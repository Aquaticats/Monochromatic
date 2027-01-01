//! What:
//! The one call that applies the run-record retention to a directory with the real clock.
//! Why:
//! It keeps `lean_run_steps.rs` free of the policy struct's field names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function sweepRecordsDirectory(directory: string, dryRun: boolean, ...): RecordsOutcome
//! ```

/// Paths.
use std::path::Path;

/// Imports the names this file uses from `crate::lean_guard`.
use crate::lean_guard::GuardEnvironment;
/// Imports the names this file uses from `crate::lean_identity`.
use crate::lean_identity::Deadline;
/// Imports the names this file uses from `crate::lean_removal`.
use crate::lean_removal::allocated_bytes_of;
/// Imports the names this file uses from `crate::lean_run_records`.
use crate::lean_run_records::{
    RecordScan,
    RecordsOutcome,
    RetentionPolicy,
    sweep_run_records_with_scan,
};

/// What:
/// `pub fn sweep_records_directory(directory: &Path, dry_run: bool, deadline: &Deadline, environment: &GuardEnvironment, max_age_seconds: i64, max_bytes: u64, protect_seconds: i64) -> RecordsOutcome`
/// sweeps one verification directory and prints its removal lines.
/// Why:
/// Each removal's proof reaches the log as it happens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function sweepRecordsDirectory(directory: string, dryRun: boolean, deadline: Deadline, env: GuardEnvironment, maxAge: number, maxBytes: number, protect: number): RecordsOutcome
/// ```
pub fn sweep_records_directory(
    directory: &Path,
    dry_run: bool,
    deadline: &Deadline,
    environment: &GuardEnvironment,
    max_age_seconds: i64,
    max_bytes: u64,
    protect_seconds: i64,
    scan: &mut RecordScan,
) -> RecordsOutcome {
    let mut log: Vec<String> = Vec::new();
    let policy: RetentionPolicy = RetentionPolicy {
        max_age_seconds,
        max_bytes,
        protect_seconds,
    };
    let outcome: RecordsOutcome = sweep_run_records_with_scan(
        directory,
        &policy,
        environment,
        crate::lean_clock::pass_now(),
        dry_run,
        deadline,
        allocated_bytes_of,
        &mut log,
        scan,
    );
    return outcome;
}
