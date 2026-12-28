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
/// The grace period of the older-compiler sweep.
use crate::lean_policy::GRACE_SECONDS;
/// The unread process table and its line.
use crate::lean_proc_scan::{
    UnreadTable,
    unread_table_line,
};
/// The disk-block counter the size cap uses.
use crate::lean_removal::allocated_bytes_of;
/// The listed profile directory and where it sits.
use crate::lean_run::unit_profile_listing::{
    ListedProfile,
    ProfilePlace,
};
/// The size unit of the report.
use crate::lean_run_report::gib;
/// The size cap planner.
use crate::lean_size_caps::SizeCap;
/// The older-compiler sweep planner.
use crate::lean_sweep_plan::OlderCompilerSweep;
/// The removal protocol and its outcome.
use crate::lean_unit_removal::{
    ProfileOutcome,
    apply_removals,
    table_unread_of,
};
/// The memory record and its triggers.
use crate::lean_units_memory::{
    FULL_PASS_INTERVAL_SECONDS,
    Remembered,
    profile_key,
    read_memory,
    save_memory,
    standing_text,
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
    let now: i64 = crate::lean_clock::pass_now();
    let (mut sweep_units, mut sweep_incremental, mut sweep_bytes): (usize, usize, u64) = (0, 0, 0);
    let (mut cap_units, mut cap_incremental, mut cap_bytes): (usize, usize, u64) = (0, 0, 0);
    let (mut age_units, mut age_bytes): (usize, u64) = (0, 0);
    let (mut age_without_a_use_file, mut age_withheld): (usize, usize) = (0, 0);
    let mut notes: Vec<String> = Vec::new();
    let mut busy: usize = 0;
    let mut unread: Vec<UnreadTable> = Vec::new();
    let mut judged: usize = 0;
    let mut read_count: usize = 0;
    let mut remembered: usize = 0;
    let mut rule: Option<AgeRule> = None;
    let mut standing: Option<AgeStanding> = None;
    if let Some(found) = base {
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
    let (mut memory, memory_notes) = match state {
        Some(directory) => read_memory(directory),
        None => (crate::lean_units_memory::UnitsMemory::default(), Vec::new()),
    };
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
    let mut memory_changed: bool = false;
    for (profile, cap, place) in profiles {
        if deadline.passed() {
            break;
        }
        let key_before: String = profile_key(profile);
        let unreadable_changed: bool = memory.unreadable.get(profile).is_some_and(|directories| {
            return directories.iter().any(|(directory, key)| {
                return !crate::lean_units_memory::unreadable_holds(directory, key);
            });
        });
        let due: bool = force_all
            || unreadable_changed
            || match memory.entries.get(profile) {
                None => true,
                Some(entry) => entry.key != key_before || now >= entry.next_due,
            };
        if !due {
            remembered += 1;
            judged += 1;
            continue;
        }
        let mut log: Vec<String> = Vec::new();
        let older: OlderCompilerSweep = OlderCompilerSweep {
            grace_seconds: GRACE_SECONDS,
        };
        let size_cap: SizeCap = SizeCap {
            cap_bytes: *cap,
            grace_seconds: GRACE_SECONDS,
            deadline: *deadline,
            count_bytes: allocated_bytes_of,
        };
        let aged_planner: Option<&dyn crate::lean_removal_decision::Planner> = match (place, &rule)
        {
            (ProfilePlace::Shared, Some(chosen)) => Some(chosen),
            _ => None,
        };
        let mut planners: Vec<&dyn crate::lean_removal_decision::Planner> = vec![&older];
        if let Some(chosen) = aged_planner {
            planners.push(chosen);
        }
        planners.push(&size_cap);
        let fast: Option<Vec<ProfileOutcome>> = crate::lean_unit_removal::apply_removals_all(
            profile,
            &planners,
            environment,
            now,
            dry_run,
            deadline,
            &mut log,
        );
        let (sweep, aged, capped): (ProfileOutcome, Option<ProfileOutcome>, ProfileOutcome) =
            match fast {
                Some(outcomes) => {
                    let mut it = outcomes.into_iter();
                    let sweep = it.next().expect("the older-compiler planner answered");
                    let aged = if aged_planner.is_some() {
                        it.next()
                    } else {
                        None
                    };
                    let capped = it.next().expect("the size-cap planner answered");
                    (sweep, aged, capped)
                }
                None => {
                    let sweep: ProfileOutcome = apply_removals(
                        profile,
                        &older,
                        environment,
                        now,
                        dry_run,
                        deadline,
                        &mut log,
                    );
                    let aged: Option<ProfileOutcome> = match aged_planner {
                        Some(chosen) => Some(apply_removals(
                            profile,
                            chosen,
                            environment,
                            now,
                            dry_run,
                            deadline,
                            &mut log,
                        )),
                        None => None,
                    };
                    let capped: ProfileOutcome = apply_removals(
                        profile,
                        &size_cap,
                        environment,
                        now,
                        dry_run,
                        deadline,
                        &mut log,
                    );
                    (sweep, aged, capped)
                }
            };
        if let Some(outcome) = &aged {
            age_units += outcome.units;
            age_bytes += outcome.bytes;
            age_without_a_use_file += outcome.without_a_use_file;
            age_withheld += outcome.withheld;
        }
        read_count += 1;
        judged += 1;
        unread.extend(
            [Some(&sweep), aged.as_ref(), Some(&capped)]
                .into_iter()
                .flatten()
                .find_map(table_unread_of),
        );
        sweep_units += sweep.units;
        sweep_incremental += sweep.incremental;
        sweep_bytes += sweep.bytes;
        cap_units += capped.units;
        cap_incremental += capped.incremental;
        cap_bytes += capped.bytes;
        let outcomes: [Option<&ProfileOutcome>; 3] = [Some(&sweep), aged.as_ref(), Some(&capped)];
        let mut next_due: Option<i64> = None;
        let mut removed_any: bool = false;
        let mut retry_soon: bool = false;
        for outcome in outcomes.into_iter().flatten() {
            if outcome.units > 0 || outcome.incremental > 0 {
                removed_any = true;
            }
            if let Some(due_at) = outcome.next_due {
                next_due = Some(match next_due {
                    Some(found) => found.min(due_at),
                    None => due_at,
                });
            }
            if outcome.table_unread.is_some()
                || (!outcome.refusals.is_empty() && outcome.unreadable_dirs.is_empty())
            {
                retry_soon = true;
            }
            if let Some(why) = &outcome.skipped {
                if why.starts_with("busy") || why.starts_with("a build is queued") {
                    busy += 1;
                    retry_soon = true;
                } else if !why.starts_with("unknown layout") {
                    notes.push(format!("  skipped {}: {why}", profile.display()));
                } else {
                    notes.push(format!("  left alone {}: {why}", profile.display()));
                }
            }
            for refusal in &outcome.refusals {
                notes.push(format!("  refused in {}: {refusal}", profile.display()));
            }
        }
        let key_after: String = profile_key(profile);
        if retry_soon || (key_after != key_before && !removed_any) {
            next_due = Some(i64::MIN);
        }
        let mut unreadable_dirs: Vec<(std::path::PathBuf, String)> = Vec::new();
        for outcome in outcomes.into_iter().flatten() {
            if !outcome.unreadable_dirs.is_empty() {
                unreadable_dirs = outcome.unreadable_dirs.clone();
                break;
            }
        }
        if unreadable_dirs.is_empty() {
            memory.unreadable.remove(profile);
        } else {
            memory.unreadable.insert(profile.clone(), unreadable_dirs);
        }
        memory.entries.insert(
            profile.clone(),
            Remembered {
                key: key_after,
                next_due: next_due.unwrap_or(i64::MAX),
            },
        );
        memory_changed = true;
    }
    let finished: bool = !deadline.passed() && judged == profiles.len();
    if finished && let Some(digest) = &triggers.pins_digest {
        memory.pins_digest = Some(digest.clone());
        memory_changed = true;
    }
    if finished {
        memory.last_full = Some(now);
        memory_changed = true;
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
    let verb: &str = if dry_run { "would remove" } else { "removed" };
    let mut lines: Vec<String> = vec![
        format!(
            "older-compiler sweep: {judged} of {} profile directories read; {verb} {sweep_units} units and {sweep_incremental} incremental directories ({}); {remembered} unchanged from memory",
            profiles.len(),
            gib(sweep_bytes)
        ),
        format!(
            "age by access time: {verb} {age_units} units ({}) in the shared build folder; {}; kept {age_without_a_use_file} units that no reusing build reads a file of, and {age_withheld} this pass left unjudged",
            gib(age_bytes),
            standing_text(standing)
        ),
        format!(
            "size caps: {verb} {cap_units} units and {cap_incremental} incremental directories ({})",
            gib(cap_bytes)
        ),
        format!(
            "profile directories with a running or queued build, retried by the next run: {busy}"
        ),
    ];
    lines.extend(unread_table_line(
        &unread,
        "profile director(ies) keep what was due in them",
    ));
    lines.extend(
        crate::lean_run_report::unique_notes(notes)
            .into_iter()
            .take(40),
    );
    return UnitsPass {
        lines,
        judged,
        read: read_count,
        remembered,
    };
}
