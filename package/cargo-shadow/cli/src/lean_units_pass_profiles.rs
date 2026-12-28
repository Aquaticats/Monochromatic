//! What:
//! The loop of one units pass over its listed profile directories:
//! which are due from memory,
//! applying the three rules,
//! and remembering what the pass saw.
//! Why:
//! It sits in a file of its own so `lean_units_pass.rs` stays under the code-line limit,
//! while the pass setup and saving stay in one place.

/// The borrowed path type this loop takes.
use std::path::Path;

/// The age rule of the shared build folder.
use crate::lean_age_plan::AgeRule;
/// The process table the guards read.
use crate::lean_guard::GuardEnvironment;
/// The run's deadline.
use crate::lean_identity::Deadline;
/// The grace period of the older-compiler sweep.
use crate::lean_policy::GRACE_SECONDS;
/// The unread process table.
use crate::lean_proc_scan::UnreadTable;
/// The disk-block counter the size cap uses.
use crate::lean_removal::allocated_bytes_of;
/// The listed profile directory and where it sits.
use crate::lean_run::unit_profile_listing::{
    ListedProfile,
    ProfilePlace,
};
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
/// The memory record of the units pass.
use crate::lean_units_memory::{
    Remembered,
    UnitsMemory,
    profile_key,
};

/// What:
/// `pub struct ProfilesRun` is what the loop over listed profile directories counted and noted.
/// Why:
/// The pass turns these counts into its summary lines and saves the memory it changed.
pub struct ProfilesRun {
    /// Notes the loop gathered.
    pub notes: Vec<String>,
    /// Profile directories retried because a build was running or queued.
    pub busy: usize,
    /// Directories whose process table was unread.
    pub unread: Vec<UnreadTable>,
    /// How many profile directories were judged.
    pub judged: usize,
    /// How many were read.
    pub read: usize,
    /// How many were unchanged in memory.
    pub remembered: usize,
    /// Units the older-compiler sweep removed.
    pub sweep_units: usize,
    /// Incremental directories the sweep removed.
    pub sweep_incremental: usize,
    /// Bytes the sweep freed.
    pub sweep_bytes: u64,
    /// Units the age rule removed.
    pub age_units: usize,
    /// Bytes the age rule freed.
    pub age_bytes: u64,
    /// Units kept because no reusing build reads a file of them.
    pub age_without_a_use_file: usize,
    /// Units this pass left unjudged.
    pub age_withheld: usize,
    /// Units the size caps removed.
    pub cap_units: usize,
    /// Incremental directories the size caps removed.
    pub cap_incremental: usize,
    /// Bytes the size caps freed.
    pub cap_bytes: u64,
    /// Whether the memory record changed.
    pub memory_changed: bool,
}

/// What:
/// `pub fn run_profiles(...) -> ProfilesRun` walks the listed profile directories once.
/// Why:
/// It reads only a directory whose key,
/// refusal or due time says its answer can differ,
/// and remembers what it saw.
pub fn run_profiles(
    profiles: &[ListedProfile],
    force_all: bool,
    rule: Option<&AgeRule>,
    now: i64,
    dry_run: bool,
    deadline: &Deadline,
    environment: &GuardEnvironment,
    memory: &mut UnitsMemory,
) -> ProfilesRun {
    let mut run: ProfilesRun = ProfilesRun {
        notes: Vec::new(),
        busy: 0,
        unread: Vec::new(),
        judged: 0,
        read: 0,
        remembered: 0,
        sweep_units: 0,
        sweep_incremental: 0,
        sweep_bytes: 0,
        age_units: 0,
        age_bytes: 0,
        age_without_a_use_file: 0,
        age_withheld: 0,
        cap_units: 0,
        cap_incremental: 0,
        cap_bytes: 0,
        memory_changed: false,
    };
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
            run.remembered += 1;
            run.judged += 1;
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
        let aged_planner: Option<&dyn crate::lean_removal_decision::Planner> = match (place, rule) {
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
                    let aged: Option<ProfileOutcome> = aged_planner.map(|chosen| {
                        return apply_removals(
                            profile,
                            chosen,
                            environment,
                            now,
                            dry_run,
                            deadline,
                            &mut log,
                        );
                    });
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
            run.age_units += outcome.units;
            run.age_bytes += outcome.bytes;
            run.age_without_a_use_file += outcome.without_a_use_file;
            run.age_withheld += outcome.withheld;
        }
        run.read += 1;
        run.judged += 1;
        run.unread.extend(
            [Some(&sweep), aged.as_ref(), Some(&capped)]
                .into_iter()
                .flatten()
                .find_map(table_unread_of),
        );
        run.sweep_units += sweep.units;
        run.sweep_incremental += sweep.incremental;
        run.sweep_bytes += sweep.bytes;
        run.cap_units += capped.units;
        run.cap_incremental += capped.incremental;
        run.cap_bytes += capped.bytes;
        let outcomes: [Option<&ProfileOutcome>; 3] = [Some(&sweep), aged.as_ref(), Some(&capped)];
        let mut next_due: Option<i64> = None;
        let mut removed_any: bool = false;
        let mut retry_soon: bool = false;
        let mut unreadable_not_quiet: bool = false;
        let mut busy_skip: bool = false;
        let mut unreadable_dirs: Vec<(std::path::PathBuf, String)> = Vec::new();
        for outcome in outcomes.iter().flatten() {
            if outcome.units > 0 || outcome.incremental > 0 {
                removed_any = true;
            }
            if let Some(due_at) = outcome.next_due {
                next_due = Some(match next_due {
                    Some(found) => found.min(due_at),
                    None => due_at,
                });
            }
            let other_refusals: usize = outcome
                .refusals
                .len()
                .saturating_sub(outcome.unreadable_refusals);
            if outcome.table_unread.is_some() || other_refusals > 0 {
                retry_soon = true;
            }
            if let Some(why) = &outcome.skipped {
                if why.starts_with("busy") || why.starts_with("a build is queued") {
                    run.busy += 1;
                    busy_skip = true;
                    retry_soon = true;
                } else if !why.starts_with("unknown layout") {
                    run.notes
                        .push(format!("  skipped {}: {why}", profile.display()));
                } else {
                    run.notes
                        .push(format!("  left alone {}: {why}", profile.display()));
                }
            }
            for refusal in &outcome.refusals {
                run.notes
                    .push(format!("  refused in {}: {refusal}", profile.display()));
            }
            if unreadable_dirs.is_empty() && !outcome.unreadable_dirs.is_empty() {
                for (directory, key) in &outcome.unreadable_dirs {
                    if crate::lean_units_listings::unreadable_is_quiet(directory, now) {
                        unreadable_dirs.push((directory.clone(), key.clone()));
                    } else {
                        unreadable_not_quiet = true;
                    }
                }
            }
        }
        if unreadable_not_quiet {
            retry_soon = true;
        }
        let key_after: String = profile_key(profile);
        if removed_any || retry_soon || key_after != key_before {
            next_due = Some(i64::MIN);
        }
        let old_unreadable = memory.unreadable.get(profile).cloned();
        let new_unreadable: Option<Vec<(std::path::PathBuf, String)>> = if busy_skip {
            old_unreadable.clone()
        } else if unreadable_dirs.is_empty() {
            None
        } else {
            Some(unreadable_dirs)
        };
        if new_unreadable != old_unreadable {
            match new_unreadable {
                Some(found) => {
                    memory.unreadable.insert(profile.clone(), found);
                }
                None => {
                    memory.unreadable.remove(profile);
                }
            }
            run.memory_changed = true;
        }
        let remembered_now: Remembered = Remembered {
            key: key_after,
            next_due: next_due.unwrap_or(i64::MAX),
        };
        if memory.entries.get(profile) != Some(&remembered_now) {
            memory.entries.insert(profile.clone(), remembered_now);
            run.memory_changed = true;
        }
    }
    return run;
}
