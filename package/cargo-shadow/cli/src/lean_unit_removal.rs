//! What:
//! The removal of units and incremental directories from one Cargo profile directory,
//! shared by the sweep of older compilers and the size caps.
//! Why:
//! The protocol is the plan's shared one (`doc/planning/lean-build-dirs.md`,
//! section "Options"):
//! classify,
//! take the profile's build locks without waiting,
//! classify again under them,
//! scan every process,
//! move every path of each unit into one trash directory by atomic rename while the locks are held,
//! release the locks,
//! then delete the trash.
//! All paths of a unit are renamed under the one lock,
//! so no cooperating cargo sees half a unit.
//! Every removal logs its proof.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function applyRemovals(profile: string, planner: Planner, env: GuardEnvironment, now: number): ProfileOutcome
//! ```

/// The decision a planner hands this protocol,
/// the claiming of its paths into the trash,
/// and the re-export of both vocabularies,
/// so a planner and a caller name them the way they always did.
pub use crate::lean_removal_claiming::{
    Claimed,
    claim_all,
    items_of_unit,
};
/// The decision a planner hands this protocol,
/// re-exported so a planner names one path for it.
pub use crate::lean_removal_decision::{
    Planner,
    Removals,
};
/// The streaming log line.
use crate::lean_run_report::emit;
/// Paths.
use std::path::{
    Path,
    PathBuf,
};

/// The proof,
/// the identities,
/// the removal primitives,
/// the reader and the sizes.
use crate::lean_guard::{
    Guard,
    GuardEnvironment,
    Guarded,
    guard_profile,
};
/// Imports the names this file uses from `crate::lean_identity`.
use crate::lean_identity::{
    Deadline,
    Identity,
};
/// Imports the names this file uses from `crate::lean_removal`.
use crate::lean_removal::{
    Refusal,
    TRASH_DIRECTORY_NAME,
    allocated_bytes_of,
    delete_claimed,
    empty_trash,
    modes_named,
};
/// Imports the names this file uses from `crate::lean_sizes`.
use crate::lean_sizes::add_tree_bytes;
/// Imports the names this file uses from `crate::lean_unit_reader`.
use crate::lean_unit_reader::{
    ProfileRead,
    read_profile,
};

/// What happened to one profile directory.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ProfileOutcome {
    /// The directory.
    pub profile: PathBuf,
    /// Why nothing was done,
    /// when nothing was.
    pub skipped: Option<String>,
    /// Units removed,
    /// or in a dry run that would be.
    pub units: usize,
    /// Incremental directories removed or that would be.
    pub incremental: usize,
    /// Disk bytes freed,
    /// or in a dry run what removal would free.
    pub bytes: u64,
    /// Entries a process was using,
    /// kept.
    pub kept_in_use: usize,
    /// Units a planner kept because no file of theirs is one a reusing build reads,
    /// so no read of them can be seen and their age cannot be judged.
    pub without_a_use_file: usize,
    /// Units a planner kept unjudged for a reason the pass states once,
    /// such as a file system that has not recorded reads for the whole bar yet.
    pub withheld: usize,
    /// Refusals,
    /// with the reason of each.
    pub refusals: Vec<String>,
}

/// What:
/// `fn bytes_of_removals(removals: &Removals, deadline: &Deadline) -> u64` measures what a dry run would free.
/// Why:
/// A report says how many bytes a run would free before it frees them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bytesOfRemovals(removals: Removals, deadline: Deadline): number
/// ```
fn bytes_of_removals(
    removals: &Removals,
    deadline: &Deadline,
) -> u64 {
    let mut seen: std::collections::HashSet<Identity> = std::collections::HashSet::new();
    let mut bytes: u64 = 0;
    for unit in &removals.units {
        for path in &unit.paths {
            bytes += add_tree_bytes(path, &mut seen, deadline, allocated_bytes_of).bytes;
        }
    }
    for directory in &removals.incremental {
        bytes += add_tree_bytes(&directory.path, &mut seen, deadline, allocated_bytes_of).bytes;
    }
    return bytes;
}

/// What:
/// `pub fn apply_removals(profile: &Path, planner: &dyn Planner, environment: &GuardEnvironment, now: i64, dry_run: bool, deadline: &Deadline, log: &mut Vec<String>) -> ProfileOutcome`
/// runs the shared protocol on one profile directory.
/// Why:
/// It is the single path by which units leave a profile directory,
/// for the sweep of older compilers and for the size caps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function applyRemovals(profile: string, planner: Planner, env: GuardEnvironment, now: number, dryRun: boolean, deadline: Deadline, log: string[]): ProfileOutcome
/// ```
pub fn apply_removals(
    profile: &Path,
    planner: &dyn Planner,
    environment: &GuardEnvironment,
    now: i64,
    dry_run: bool,
    deadline: &Deadline,
    log: &mut Vec<String>,
) -> ProfileOutcome {
    let mut outcome: ProfileOutcome = ProfileOutcome {
        profile: profile.to_path_buf(),
        ..ProfileOutcome::default()
    };
    let first: Removals = match read_profile(profile) {
        ProfileRead::Known(units) => planner.plan(&units, now),
        ProfileRead::Unknown(reason) => {
            outcome.skipped = Some(format!("unknown layout: {reason}"));
            return outcome;
        }
    };
    outcome.without_a_use_file = first.without_a_use_file;
    outcome.withheld = first.withheld;
    for line in &first.kept_notes {
        emit(log, line.clone());
    }
    if first.units.is_empty() && first.incremental.is_empty() {
        return outcome;
    }
    if dry_run {
        outcome.units = first.units.len();
        outcome.incremental = first.incremental.len();
        outcome.bytes = bytes_of_removals(&first, deadline);
        // What: a dry run names each unit it would remove, with what the planner says about it.
        // Why: the answer a dry run gives is the one a person reads before a real pass,
        // and a unit with a reason of its own must not be reduced to a count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // first.units.forEach((unit, index) => { const note = first.unitNotes[index]; emit(log, note === undefined ? `would remove unit ${unit.label}` : `would remove unit ${unit.label}: ${note}`); });
        // ```
        for (index, unit) in first.units.iter().enumerate() {
            match first.unit_notes.get(index) {
                Some(note) => emit(log, format!("would remove unit {}: {note}", unit.label)),
                None => emit(log, format!("would remove unit {}", unit.label)),
            }
        }
        return outcome;
    }
    let guarded: Guarded = match guard_profile(profile, environment) {
        Guard::Ready(ready) => ready,
        Guard::Skip(reason) => {
            outcome.skipped = Some(reason);
            return outcome;
        }
    };
    // Classified again under the locks: what was judged before them may have changed.
    let second: Removals = match read_profile(profile) {
        ProfileRead::Known(units) => planner.plan(&units, now),
        ProfileRead::Unknown(reason) => {
            outcome.skipped = Some(format!("unknown layout under the locks: {reason}"));
            return outcome;
        }
    };
    outcome.without_a_use_file = second.without_a_use_file;
    outcome.withheld = second.withheld;
    let trash: PathBuf = profile.join(TRASH_DIRECTORY_NAME);
    let sweep = empty_trash(&trash);
    // What: the pass says what the sweep deleted, what it left and what it finished or could not finish.
    // Why: the lines are written once, in `lean_removal::emit_sweep`, so no one of the three passes goes silent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // emitSweep(sweep, trash, log);
    // ```
    crate::lean_removal::emit_sweep(&sweep, &trash, log);
    outcome.refusals.extend(sweep.failures);
    let claimed: Vec<Claimed> = claim_all(&guarded, &second, &trash, &mut outcome, log);
    drop(guarded);
    for entry in claimed {
        match delete_claimed(&entry.target, entry.identity, allocated_bytes_of) {
            Ok(deleted) => {
                outcome.bytes += deleted.bytes;
                if let Some(line) = entry.line {
                    emit(log, format!("{line}{}", modes_named(&deleted.modes_added)));
                }
            }
            Err(Refusal::PartlyRemoved {
                deleted,
                ..
            }) => {
                // The unit is half gone: say so, and let the summary name what stayed and why.
                outcome.bytes += deleted.bytes;
                let modes: String = modes_named(&deleted.modes_added);
                match entry.line {
                    Some(line) => emit(log, format!("{line}{modes}")),
                    None => emit(
                        log,
                        format!("partly removed {}{modes}", entry.target.display()),
                    ),
                }
                outcome.refusals.push(format!(
                    "{} was only partly removed: {} disk bytes are gone and {} part(s) stay, each because: {}",
                    entry.target.display(),
                    deleted.bytes,
                    deleted.remaining.len(),
                    deleted.remaining.join("; ")
                ));
            }
            Err(refusal) => outcome.refusals.push(refusal.to_string()),
        }
    }
    let _ = std::fs::remove_dir(&trash);
    return outcome;
}

/// The tests of the lines a pass and a dry run print,
/// and of the status-change floor on the rules that already read a time.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so the module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "lean_age_lines_tests.rs"]
mod lean_age_lines_tests;
