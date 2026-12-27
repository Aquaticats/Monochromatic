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

use std::path::{
    Path,
    PathBuf,
};

use crate::lean_age_plan::{
    AgeRule,
    AgeStanding,
};
use crate::lean_age_record::record_for;
use crate::lean_guard::GuardEnvironment;
use crate::lean_identity::Deadline;
use crate::lean_policy::GRACE_SECONDS;
use crate::lean_proc_scan::{
    UnreadTable,
    unread_table_line,
};
use crate::lean_removal::allocated_bytes_of;
use crate::lean_run::unit_profile_listing::{
    ListedProfile,
    ProfilePlace,
};
use crate::lean_run_report::gib;
use crate::lean_size_caps::SizeCap;
use crate::lean_sweep_plan::OlderCompilerSweep;
use crate::lean_unit_removal::{
    ProfileOutcome,
    apply_removals,
    table_unread_of,
};
use crate::lean_units_memory::{
    FULL_PASS_INTERVAL_SECONDS,
    Remembered,
    profile_key,
    read_memory,
    save_memory,
};

/// What:
/// `pub struct UnitsTriggers` is what can make the pass read every profile directory at once.
/// Why:
/// A changed pinned compiler,
/// a full drive,
/// or the long interval can change an answer a key does not show.
#[derive(Clone, Debug, Default)]
pub struct UnitsTriggers {
    /// The digest of the pinned toolchain names,
    /// or nothing when the caller does not name it.
    pub pins_digest: Option<String>,
    /// Whether free room on the build drive is below its bound.
    pub room_short: bool,
}

/// What:
/// `pub struct UnitsPass` is what one pass over the profile directories did.
/// Why:
/// The processed count is where the next run continues,
/// and the lines are what the run reports.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct UnitsPass {
    /// The lines the pass reports.
    pub lines: Vec<String>,
    /// How many of the profile directories it was given were processed before the deadline stopped it.
    pub judged: usize,
    /// How many of those were actually read.
    pub read: usize,
    /// How many were skipped because the memory said they were unchanged.
    pub remembered: usize,
}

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
        let due: bool = force_all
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
        let sweep: ProfileOutcome = apply_removals(
            profile,
            &OlderCompilerSweep {
                grace_seconds: GRACE_SECONDS,
            },
            environment,
            now,
            dry_run,
            deadline,
            &mut log,
        );
        let aged: Option<ProfileOutcome> = match (place, &rule) {
            (ProfilePlace::Shared, Some(chosen)) => Some(apply_removals(
                profile,
                chosen,
                environment,
                now,
                dry_run,
                deadline,
                &mut log,
            )),
            _ => None,
        };
        if let Some(outcome) = &aged {
            age_units += outcome.units;
            age_bytes += outcome.bytes;
            age_without_a_use_file += outcome.without_a_use_file;
            age_withheld += outcome.withheld;
        }
        let capped: ProfileOutcome = apply_removals(
            profile,
            &SizeCap {
                cap_bytes: *cap,
                grace_seconds: GRACE_SECONDS,
                deadline: *deadline,
                count_bytes: allocated_bytes_of,
            },
            environment,
            now,
            dry_run,
            deadline,
            &mut log,
        );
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
            if outcome.table_unread.is_some() || !outcome.refusals.is_empty() {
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
        if removed_any || retry_soon || key_after != key_before {
            next_due = Some(i64::MIN);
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
            "older-compiler sweep: {judged} of {} profile directories read ({remembered} unchanged from memory); {verb} {sweep_units} units and {sweep_incremental} incremental directories ({})",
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

/// What:
/// `fn standing_text(standing: Option<AgeStanding>) -> String` is whether the age rule could judge anything.
/// Why:
/// A quiet pass and a silent mount cannot read alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standingText = (s?: AgeStanding): string => ...
/// ```
fn standing_text(standing: Option<AgeStanding>) -> String {
    return match standing {
        Some(AgeStanding::Ready) => String::from(
            "every unit was judged by the newer of its access time and its status-change time",
        ),
        Some(AgeStanding::Waiting {
            seconds_left,
        }) => format!(
            "nothing was judged by age yet, because the bar has {} left to run since this tool first saw reads recorded here",
            crate::lean_age_plan::days(seconds_left)
        ),
        Some(AgeStanding::NeverRecorded) => String::from(
            "nothing was judged by age, because the mount records no read at all and an old access time there proves nothing",
        ),
        None => String::from("no shared build folder was found, so nothing was judged by age"),
    };
}
