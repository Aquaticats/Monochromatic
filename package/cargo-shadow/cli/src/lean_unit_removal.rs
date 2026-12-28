//! What:
//! The removal of units and incremental directories from one Cargo profile directory,
//! shared by the sweep of older compilers and the size caps.
//! Why:
//! The protocol is the plan's shared one (`doc/planning/lean-build-dirs.md`,
//! section "Options"):
//! finish what an earlier pass claimed into this profile directory's trash,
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
    profile_busy_reason,
};
/// Imports the names this file uses from `crate::lean_identity`.
use crate::lean_identity::{
    Deadline,
    Identity,
};
/// What:
///     `UnreadTable` says the process table was not read whole.
/// Why:
///     The outcome of a directory carries it up to the step,
///     which says it once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type UnreadTable } from './lean-proc-scan.ts'
/// ```
use crate::lean_proc_scan::UnreadTable;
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
    ProfileUnits,
    read_profile,
};

/// What a profile outcome says when the deadline stopped the read of its directory:
/// no list of a walk that did not finish is a list of what the directory holds.
pub const CUT_READ: &str =
    "the deadline passed while reading the profile directory, so nothing in it was judged";

/// What:
///     `table_unread_of` copies out why a pass over a directory kept what was due,
///     when the process table was not read.
///     `&ProfileOutcome` borrows the outcome,
///     and `clone` copies the refusal out of it.
/// Why:
///     The units step asks this of each of its passes,
///     and a named function is what `find_map` is handed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tableUnreadOf = (outcome: ProfileOutcome): UnreadTable | undefined => outcome.tableUnread
/// ```
pub(crate) fn table_unread_of(outcome: &ProfileOutcome) -> Option<UnreadTable> {
    return outcome.table_unread.clone();
}

/// What happened to one profile directory.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ProfileOutcome {
    /// The directory.
    pub profile: PathBuf,
    /// Why nothing was done,
    /// when nothing was.
    pub skipped: Option<String>,
    /// Why nothing left the directory,
    /// when something in it was due and the process table could not be read.
    /// What:
    /// `Option<UnreadTable>` is the refusal or nothing;
    /// it is not text in `skipped`,
    /// so the step can print one line for all such directories.
    pub table_unread: Option<UnreadTable>,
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
    /// The first second at which this directory's answer can differ by age alone,
    /// or nothing when no age changes it.
    pub next_due: Option<i64>,
    /// Refusals,
    /// with the reason of each.
    pub refusals: Vec<String>,
    /// The unreadable fingerprint directories with the metadata key each had.
    pub unreadable_dirs: Vec<(PathBuf, String)>,
    /// How many of the refusals are the unreadable fingerprint directories' own names.
    pub unreadable_refusals: usize,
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
/// `fn note_unreadable(units: &ProfileUnits, outcome: &mut ProfileOutcome)` names every fingerprint directory the reader could
/// not read.
/// Why:
/// The owner allowed this reader its parsing of Cargo's internal files on the condition that a directory it does not recognise
/// is left untouched and reported,
/// and a fingerprint whose compiler cannot be read is that case:
/// the unit is left alone,
/// and a person is told which fingerprint it was,
/// because a profile directory of unreadable fingerprints otherwise looked like one with nothing to do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteUnreadable(units: ProfileUnits, outcome: ProfileOutcome): void
/// ```
fn note_unreadable(
    units: &ProfileUnits,
    outcome: &mut ProfileOutcome,
) {
    for label in &units.unreadable {
        outcome.refusals.push(format!(
            "{label} is a fingerprint directory this reader could not read, so its unit is left untouched"
        ));
        outcome.unreadable_refusals += 1;
    }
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
    let first: Removals = match read_profile(profile, deadline) {
        ProfileRead::Known(units) => {
            outcome.unreadable_dirs = units.unreadable_dirs.clone();
            note_unreadable(&units, &mut outcome);
            planner.plan(&units, now)
        }
        ProfileRead::Unknown(reason) => {
            outcome.skipped = Some(format!("unknown layout: {reason}"));
            return outcome;
        }
        // What: a read the deadline stopped is a skip, never a `Known` with fewer units.
        // Why: a partial list would look like a profile directory with nothing to do, which is the one shape that could make a size
        // cap judge a removal from part of a unit's paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'cut': outcome.skipped = CUT_READ; return outcome;
        // ```
        ProfileRead::Cut => {
            outcome.skipped = Some(String::from(CUT_READ));
            return outcome;
        }
    };
    outcome.without_a_use_file = first.without_a_use_file;
    outcome.withheld = first.withheld;
    outcome.next_due = first.next_due;
    for line in &first.kept_notes {
        emit(log, line.clone());
    }
    // What: the trash of an earlier pass is finished before the decision on this pass's own work.
    // Why: a claim a killed pass left in a quiet profile directory was never finished and its disk was never freed,
    // because the pass returned before it swept the trash whenever it had nothing to remove.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trash = join(profile, TRASH_DIRECTORY_NAME);
    // if (!dryRun) { const sweep = emptyTrash(trash, deadline); emitSweep(sweep, trash, log); outcome.refusals.push(...sweep.failures); }
    // ```
    let trash: PathBuf = profile.join(TRASH_DIRECTORY_NAME);
    if !dry_run {
        let sweep = empty_trash(&trash, deadline);
        crate::lean_removal::emit_sweep(&sweep, &trash, log);
        outcome.refusals.extend(sweep.failures);
    }
    if first.units.is_empty() && first.incremental.is_empty() {
        let _ = std::fs::remove_dir(&trash);
        return outcome;
    }
    if dry_run {
        outcome.next_due = Some(now);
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
    let guarded: Guarded = match guard_profile(profile, environment, deadline) {
        Guard::Ready(ready) => ready,
        Guard::TableUnread(unread) => {
            outcome.table_unread = Some(unread);
            outcome.next_due = Some(now);
            return outcome;
        }
        Guard::Skip(reason) => {
            if reason.starts_with("busy") || reason.starts_with("a build is queued") {
                outcome.next_due = Some(now);
            }
            outcome.skipped = Some(reason);
            return outcome;
        }
    };
    // Classified again under the locks: what was judged before them may have changed.
    let second: Removals = match read_profile(profile, deadline) {
        ProfileRead::Known(units) => planner.plan(&units, now),
        ProfileRead::Unknown(reason) => {
            outcome.skipped = Some(format!("unknown layout under the locks: {reason}"));
            return outcome;
        }
        ProfileRead::Cut => {
            outcome.skipped = Some(String::from(CUT_READ));
            return outcome;
        }
    };
    outcome.without_a_use_file = second.without_a_use_file;
    outcome.withheld = second.withheld;
    outcome.next_due = second.next_due;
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

/// What:
/// `pub fn apply_removals_all(profile, planners, environment, now, dry_run, deadline, log) -> Option<Vec<ProfileOutcome>>` answers all planners from one read when none of them removes anything.
/// Why:
/// A due profile directory that has nothing to remove was read once for each of the three rules;
/// one read is enough to learn that,
/// and a busy folder is skipped without reading anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function applyRemovalsAll(profile, planners, env, now, dryRun, deadline, log): ProfileOutcome[] | undefined { ... }
/// ```
pub fn apply_removals_all(
    profile: &Path,
    planners: &[&dyn Planner],
    environment: &GuardEnvironment,
    now: i64,
    dry_run: bool,
    deadline: &Deadline,
    log: &mut Vec<String>,
) -> Option<Vec<ProfileOutcome>> {
    let mut outcomes: Vec<ProfileOutcome> = Vec::with_capacity(planners.len());
    if let Some(reason) = profile_busy_reason(profile, environment) {
        for _ in planners {
            outcomes.push(ProfileOutcome {
                profile: profile.to_path_buf(),
                skipped: Some(reason.clone()),
                next_due: Some(now),
                ..ProfileOutcome::default()
            });
        }
        return Some(outcomes);
    }
    let trash: PathBuf = profile.join(TRASH_DIRECTORY_NAME);
    if !dry_run && trash.exists() {
        return None;
    }
    let units: ProfileUnits = match read_profile(profile, deadline) {
        ProfileRead::Known(found) => found,
        ProfileRead::Unknown(reason) => {
            for _ in planners {
                outcomes.push(ProfileOutcome {
                    profile: profile.to_path_buf(),
                    skipped: Some(format!("unknown layout: {reason}")),
                    ..ProfileOutcome::default()
                });
            }
            return Some(outcomes);
        }
        ProfileRead::Cut => {
            for _ in planners {
                outcomes.push(ProfileOutcome {
                    profile: profile.to_path_buf(),
                    skipped: Some(String::from(CUT_READ)),
                    ..ProfileOutcome::default()
                });
            }
            return Some(outcomes);
        }
    };
    let mut plans: Vec<Removals> = Vec::with_capacity(planners.len());
    for planner in planners {
        let plan: Removals = planner.plan(&units, now);
        if !plan.units.is_empty() || !plan.incremental.is_empty() {
            return None;
        }
        plans.push(plan);
    }
    for plan in plans {
        let mut outcome: ProfileOutcome = ProfileOutcome {
            profile: profile.to_path_buf(),
            unreadable_dirs: units.unreadable_dirs.clone(),
            ..ProfileOutcome::default()
        };
        note_unreadable(&units, &mut outcome);
        outcome.without_a_use_file = plan.without_a_use_file;
        outcome.withheld = plan.withheld;
        outcome.next_due = plan.next_due;
        for line in &plan.kept_notes {
            emit(log, line.clone());
        }
        outcomes.push(outcome);
    }
    return Some(outcomes);
}

/// The tests of the lines a pass and a dry run print,
/// and of the status-change floor on the rules that already read a time.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so the module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "lean_age_lines_tests.rs"]
mod lean_age_lines_tests;
