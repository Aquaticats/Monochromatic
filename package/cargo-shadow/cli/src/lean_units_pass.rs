//! What:
//! The pass over profile directories of mechanisms B and E,
//! remembering what each directory looked like when it was last judged.
//! Why:
//! A service pass over thousands of unchanged profile directories has the same answer as the last pass,
//! so only a directory whose cheap key changed,
//! whose age reached a due time,
//! or one owed because room is short or the pinned compilers changed is read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function sweepAndCap(profiles: ListedProfile[], base: string | undefined, state: string | undefined, dryRun: boolean, deadline: Deadline, env: GuardEnvironment): UnitsPass
//! ```

/// The borrowed path type this pass takes.
use std::path::Path;

/// The age rule and its standing.
use crate::lean_age_plan::{
    AgeRule,
    AgeStanding,
};
/// The record of when reads were first seen recorded.
use crate::lean_age_record::record_for;
/// The process table the guards read.
use crate::lean_guard::GuardEnvironment;
/// The run's deadline.
use crate::lean_identity::Deadline;
/// The listed profile directory and where it sits.
use crate::lean_run::unit_profile_listing::ListedProfile;
/// The memory record and its triggers.
use crate::lean_units_memory::{
    FULL_PASS_INTERVAL_SECONDS,
    UnitsMemory,
    read_memory,
    save_memory,
};
/// Re-exports the triggers and what one pass did.
pub use crate::lean_units_memory::{
    UnitsPass,
    UnitsTriggers,
};

/// What:
/// `pub fn sweep_and_cap(...) -> UnitsPass` runs the three rules over the listed profile directories,
/// reading only those whose remembered key or due time says their answer can differ.
/// Why:
/// Mechanisms B,
/// the age rule and E share the protocol and the directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function sweepAndCap(profiles, base, state, dryRun, deadline, env): UnitsPass
/// ```
pub fn sweep_and_cap(
    profiles: &[ListedProfile],
    base: Option<&Path>,
    state: Option<&Path>,
    dry_run: bool,
    deadline: &Deadline,
    environment: &GuardEnvironment,
) -> UnitsPass {
    return sweep_and_cap_with(
        profiles,
        base,
        state,
        dry_run,
        deadline,
        environment,
        &UnitsTriggers::default(),
    );
}

/// What:
/// `pub fn sweep_and_cap_with(...) -> UnitsPass` is `sweep_and_cap` with the triggers that force every profile to be read.
/// Why:
/// The run names the pinned compilers and whether room is short;
/// a direct call reads with no trigger.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function sweepAndCapWith(profiles, base, state, dryRun, deadline, env, triggers): UnitsPass
/// ```
pub fn sweep_and_cap_with(
    profiles: &[ListedProfile],
    base: Option<&Path>,
    state: Option<&Path>,
    dry_run: bool,
    deadline: &Deadline,
    environment: &GuardEnvironment,
    triggers: &UnitsTriggers,
) -> UnitsPass {
    let (memory, memory_notes) = match state {
        Some(directory) => read_memory(directory),
        None => (UnitsMemory::default(), Vec::new()),
    };
    return sweep_and_cap_loaded(
        profiles,
        base,
        state,
        dry_run,
        deadline,
        environment,
        triggers,
        memory,
        memory_notes,
        None,
    );
}

/// What:
/// `pub(crate) fn sweep_and_cap_loaded(...) -> UnitsPass` is the pass given the memory the caller already read once.
/// Why:
/// One pass reads the memory record once and hands it here instead of reading it again.
pub(crate) fn sweep_and_cap_loaded(
    profiles: &[ListedProfile],
    base: Option<&Path>,
    state: Option<&Path>,
    dry_run: bool,
    deadline: &Deadline,
    environment: &GuardEnvironment,
    triggers: &UnitsTriggers,
    mut memory: UnitsMemory,
    memory_notes: Vec<String>,
    known_profiles: Option<&[ListedProfile]>,
) -> UnitsPass {
    let now: i64 = crate::lean_clock::pass_now();
    let mut notes: Vec<String> = Vec::new();
    let mut rule: Option<AgeRule> = None;
    let mut standing: Option<AgeStanding> = None;
    let mut age_root: Option<&Path> = base;
    if age_root.is_none() {
        for (profile, _, _) in profiles {
            age_root = Some(profile.as_path());
            break;
        }
    }
    if let Some(found) = age_root {
        let (record, lines) = record_for(found, state, now);
        notes.extend(lines);
        if let Some(made) = &record {
            rule = Some(AgeRule {
                recorded_since: made.since,
            });
            standing = Some(match made.since {
                None => AgeStanding::NeverRecorded,
                Some(since) => {
                    let waited: i64 = now.saturating_sub(since);
                    if waited < crate::lean_policy::UNIT_AGE_BAR_SECONDS {
                        AgeStanding::Waiting {
                            seconds_left: crate::lean_policy::UNIT_AGE_BAR_SECONDS - waited,
                        }
                    } else {
                        AgeStanding::Ready
                    }
                }
            });
        }
    }
    notes.extend(memory_notes);
    let mut force_all: bool = triggers.room_short;
    if let Some(digest) = &triggers.pins_digest
        && memory.pins_digest.as_ref() != Some(digest)
    {
        force_all = true;
    }
    if match memory.last_full {
        None => true,
        Some(last) => now.saturating_sub(last) >= FULL_PASS_INTERVAL_SECONDS,
    } {
        force_all = true;
    }
    let mut run: crate::lean_units_pass_profiles::ProfilesRun =
        crate::lean_units_pass_profiles::run_profiles(
            profiles,
            force_all,
            rule.as_ref(),
            now,
            dry_run,
            deadline,
            environment,
            &mut memory,
        );
    notes.append(&mut run.notes);
    let mut memory_changed: bool = run.memory_changed;
    let judged: usize = run.judged;
    let read_count: usize = run.read;
    let remembered: usize = run.remembered;
    let finished: bool = !deadline.passed() && judged == profiles.len();
    if finished
        && let Some(digest) = &triggers.pins_digest
        && memory.pins_digest.as_ref() != Some(digest)
    {
        memory.pins_digest = Some(digest.clone());
        memory_changed = true;
    }
    if finished && force_all && memory.last_full != Some(now) {
        memory.last_full = Some(now);
        memory_changed = true;
    }
    if let Some(known) = known_profiles
        && !deadline.passed()
    {
        let current: std::collections::HashSet<&std::path::PathBuf> =
            known.iter().map(|(profile, _, _)| return profile).collect();
        let before: usize = memory.unreadable.len();
        memory
            .unreadable
            .retain(|profile, _| return current.contains(profile));
        if memory.unreadable.len() != before {
            memory_changed = true;
        }
    }
    if let Some(directory) = state
        && memory_changed
        && !dry_run
        && let Err(reason) = save_memory(directory, &memory)
    {
        notes.push(format!(
            "units memory: could not save the record in {}: {reason}",
            directory.display()
        ));
    }
    return crate::lean_units_pass_report::pass_lines(crate::lean_units_pass_report::PassCounts {
        dry_run,
        profiles: profiles.len(),
        judged,
        remembered,
        read: read_count,
        sweep_units: run.sweep_units,
        sweep_incremental: run.sweep_incremental,
        sweep_bytes: run.sweep_bytes,
        age_units: run.age_units,
        age_bytes: run.age_bytes,
        age_without_a_use_file: run.age_without_a_use_file,
        age_withheld: run.age_withheld,
        standing,
        cap_units: run.cap_units,
        cap_incremental: run.cap_incremental,
        cap_bytes: run.cap_bytes,
        busy: run.busy,
        unread: run.unread,
        notes,
    });
}
