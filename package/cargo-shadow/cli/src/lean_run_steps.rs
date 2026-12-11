//! What:
//! The steps of a lean-folder run that sweep profile directories,
//! run records,
//! toolchains and Podman,
//! each returning its summary lines.
//! Why:
//! `lean_run.rs` orders the steps;
//! each step here only wires one mechanism to the real machine
//! (the real `/proc`,
//! the real `rustup`,
//! the real `podman`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function sweepAndCap(profiles: [string, number][], dryRun: boolean, deadline: Deadline, env: GuardEnvironment): string[]
//! ```

/// Paths and child processes.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the age rule and whether an access time can decide anything yet.
use crate::lean_age_plan::{
    AgeRule,
    AgeStanding,
};
/// Imports the record of when the file system was first seen recording reads.
use crate::lean_age_record::record_for;
/// Imports the names this file uses from `crate::lean_container_references`.
use crate::lean_container_references::collect_references;
/// Imports the names this file uses from `crate::lean_guard`.
use crate::lean_guard::GuardEnvironment;
/// Imports the names this file uses from `crate::lean_identity`.
use crate::lean_identity::Deadline;
/// Imports the names this file uses from `crate::lean_podman_cleanup`.
use crate::lean_podman_cleanup::clean_podman;
/// Imports the names this file uses from `crate::lean_podman_real`.
use crate::lean_podman_real::RealPodman;
/// Imports the numbers of the cleanup and where a profile directory sits.
use crate::lean_policy::{
    GRACE_SECONDS,
    RECORD_CAP_BYTES,
    RECORD_PROTECT_SECONDS,
    RECORD_RETENTION_SECONDS,
};
/// Imports the names this file uses from `crate::lean_removal`.
use crate::lean_removal::allocated_bytes_of;
/// Re-exports the toolchain step,
/// which lives in a file of its own because this one has no code line left (`rust/max-lines`,
/// 300).
pub use crate::lean_run::toolchain_step::run_toolchains;
/// Imports where a listed profile directory sits,
/// and what a listed one is.
use crate::lean_run::unit_profile_listing::{
    ListedProfile,
    ProfilePlace,
};
/// Imports the names this file uses from `crate::lean_run_records_glue`.
use crate::lean_run_records_glue::sweep_records_directory;
/// Imports the names this file uses from `crate::lean_run_report`.
use crate::lean_run_report::gib;
/// Imports the names this file uses from `crate::lean_size_caps`.
use crate::lean_size_caps::SizeCap;
/// Imports the names this file uses from `crate::lean_sweep_plan`.
use crate::lean_sweep_plan::OlderCompilerSweep;
/// Imports the names this file uses from `crate::lean_unit_removal`.
use crate::lean_unit_removal::{
    ProfileOutcome,
    apply_removals,
};

/// What:
/// `pub struct UnitsPass` is what one pass over the profile directories did.
/// Why:
/// The count of judged directories is where the next run continues,
/// and the lines are what the run reports.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct UnitsPass {
    /// The lines the pass reports.
    pub lines: Vec<String>,
    /// How many of the profile directories it was given were judged before the deadline stopped it.
    pub judged: usize,
}

/// What:
/// `pub fn sweep_and_cap(profiles: &[ListedProfile], base: Option<&Path>, state: Option<&Path>, dry_run: bool, deadline: &Deadline, environment: &GuardEnvironment) -> UnitsPass`
/// runs the older-compiler sweep,
/// then removal by age,
/// then the size cap on each profile directory.
/// Why:
/// Mechanisms B and E share the protocol and the directories;
/// B runs first so E sizes what is left,
/// and the age rule sits between them,
/// in the shared build folder only,
/// so the cap sizes what the bar leaves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function sweepAndCap(profiles: ListedProfile[], base: string | undefined, state: string | undefined, dryRun: boolean, deadline: Deadline, env: GuardEnvironment): UnitsPass
/// ```
pub fn sweep_and_cap(
    profiles: &[ListedProfile],
    base: Option<&Path>,
    state: Option<&Path>,
    dry_run: bool,
    deadline: &Deadline,
    environment: &GuardEnvironment,
) -> UnitsPass {
    // What: `now` is the clock this pass weighs every age against, which is the wall clock less any step it was set forward by.
    // Why: a step of the wall clock puts every unit past the bar at once, and the units pass, the older-compiler sweep and the size
    // caps all weigh the same one clock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const now: number = leanClock.passNow();
    // ```
    let now: i64 = crate::lean_clock::pass_now();
    let (mut sweep_units, mut sweep_incremental, mut sweep_bytes): (usize, usize, u64) = (0, 0, 0);
    let (mut cap_units, mut cap_incremental, mut cap_bytes): (usize, usize, u64) = (0, 0, 0);
    let (mut age_units, mut age_bytes): (usize, u64) = (0, 0);
    let (mut age_without_a_use_file, mut age_withheld): (usize, usize) = (0, 0);
    let mut notes: Vec<String> = Vec::new();
    let mut busy: usize = 0;
    let mut judged: usize = 0;
    // What: `standing` is whether an access time can decide anything here, and `recorded_since` the moment the bar counts from.
    // Why: the answer is about the whole build folder rather than one unit, and a mount that records no read keeps everything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let rule: AgeRule | undefined = undefined;
    // let standing: AgeStanding | undefined = undefined;
    // if (base !== undefined) { const [record, lines] = recordFor(base); notes.push(...lines); rule = record?.since !== undefined ? { recordedSince: record.since } : undefined; standing = record === undefined ? 'never-recorded' : record.since === undefined ? 'never-recorded' : (now - record.since < BAR ? { waiting: BAR - (now - record.since) } : 'ready'); }
    // ```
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
    for (profile, cap, place) in profiles {
        if deadline.passed() {
            break;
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
        // What: `aged` is the age rule's answer for this directory, and an empty one for a checkout's own target directory.
        // Why: the owner's words name cargo's build folder, so the bar reaches the shared one only,
        // and a checkout's directory keeps the sweep and the cap as today.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const aged = (place === 'shared-build-folder' && rule !== undefined) ? applyRemovals(profile, rule, env, now, dryRun, deadline, log) : undefined;
        // ```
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
        judged += 1;
        sweep_units += sweep.units;
        sweep_incremental += sweep.incremental;
        sweep_bytes += sweep.bytes;
        cap_units += capped.units;
        cap_incremental += capped.incremental;
        cap_bytes += capped.bytes;
        for outcome in [Some(&sweep), aged.as_ref(), Some(&capped)]
            .into_iter()
            .flatten()
        {
            if let Some(why) = &outcome.skipped {
                if why.starts_with("busy") || why.starts_with("a build is queued") {
                    busy += 1;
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
    }
    let verb: &str = if dry_run { "would remove" } else { "removed" };
    let mut lines: Vec<String> = vec![
        format!(
            "older-compiler sweep: {judged} of {} profile directories read; {verb} {sweep_units} units and {sweep_incremental} incremental directories ({})",
            profiles.len(),
            gib(sweep_bytes)
        ),
        // What: the age rule's own summary line, with what it kept and why.
        // Why: a pass that removes nothing by age has to say whether the bar has passed and whether the file system records reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines.push(`age by access time: ${verb} ${ageUnits} units (${gib(ageBytes)}) in the shared build folder; kept ${ageWithoutAUseFile} units no reusing build reads a file of, and ${ageWithheld} the wait or a silent mount left unjudged`);
        // ```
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
    lines.extend(
        crate::lean_run_report::unique_notes(notes)
            .into_iter()
            .take(40),
    );
    return UnitsPass {
        lines,
        judged,
    };
}

/// What:
/// `fn standing_text(standing: Option<AgeStanding>) -> String` is whether the age rule could judge anything,
/// in the words a person reads in the pass's own line.
/// Why:
/// A pass that removes nothing by age says which of the three reasons kept it from judging,
/// so a quiet pass and a silent mount cannot read alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standingText = (s?: AgeStanding): string => s === 'ready' ? 'every unit was judged by the newer of its access and status-change times' : s === undefined ? 'no shared build folder was found, so nothing was judged by age' : s === 'never-recorded' ? 'nothing was judged by age, because the mount records no read' : `nothing was judged by age yet, because the bar has ${s.waiting} of a second left to run since reads were first seen recorded`;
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

/// What:
/// `pub fn run_podman(main_checkout: &Path, dry_run: bool, deadline: &Deadline) -> Vec<String>` removes unused images and volumes.
/// Why:
/// The owner's answer "Podman images,
/// volumes (Recommended)":
/// as the user,
/// never as root.
/// The deadline reaches the listing of named tags and the removal loop,
/// so no `podman rmi` starts after the run's bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runPodman(mainCheckout: string, dryRun: boolean, deadline: Deadline): string[]
/// ```
pub fn run_podman(
    main_checkout: &Path,
    dry_run: bool,
    deadline: &Deadline,
) -> Vec<String> {
    let Some(references) = collect_references(main_checkout, deadline) else {
        return vec![String::from(
            "podman: the deadline passed while reading the sources for named tags, so nothing was judged",
        )];
    };
    let mut log: Vec<String> = Vec::new();
    let outcome = clean_podman(
        &RealPodman::default(),
        &references,
        GRACE_SECONDS,
        crate::lean_clock::pass_now(),
        dry_run,
        deadline,
        &mut log,
    );
    let verb: &str = if dry_run { "would remove" } else { "removed" };
    // What: the summary says which of the two lists Podman never answered, and counts only what was judged.
    // Why: a pass whose lists could not be asked read as a pass that had looked and found nothing to do (Low 1 of the
    // alpha.20 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unasked = [!outcome.imagesListed ? 'images' : '', !outcome.volumesListed ? 'volumes' : ''].filter(Boolean);
    // ```
    let mut unasked: Vec<&str> = Vec::new();
    if !outcome.images_listed {
        unasked.push("images");
    }
    if !outcome.volumes_listed {
        unasked.push("volumes");
    }
    let mut lines: Vec<String> = Vec::new();
    if unasked.is_empty() {
        lines.push(format!(
            "podman: {verb} {} images and {} volumes; {} images were gone with another one of this run; kept {} images and {} volumes; a volume's creation, never its last use, is the age it was judged on",
            outcome.images.len(),
            outcome.volumes.len(),
            outcome.gone_with_another.len(),
            outcome.kept_images.len(),
            outcome.kept_volumes.len()
        ));
    } else {
        lines.push(format!(
            "podman: this pass judged no {} at all, because Podman could not be asked for the list; nothing of that kind was removed and the failures are named below",
            unasked.join(" and no ")
        ));
        let judged: String = format!(
            "{verb} {} images and {} volumes; {} images were gone with another one of this run; kept {} images and {} volumes",
            outcome.images.len(),
            outcome.volumes.len(),
            outcome.gone_with_another.len(),
            outcome.kept_images.len(),
            outcome.kept_volumes.len()
        );
        lines.push(format!("  what this pass did judge: {judged}"));
    }
    // What: a loop the run's deadline stopped says so, after what it did judge.
    // Why: what was not reached waits for the next run, which judges it again from Podman's own lists, and a summary that
    // printed only the counts read as a finished mechanism.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (outcome.cut) lines.push("  the run's deadline passed while removing images and volumes; what was not reached waits for the next run");
    // ```
    if outcome.cut {
        lines.push(String::from(
            "  the run's deadline passed while removing images and volumes; what was not reached waits for the next run",
        ));
    }
    for failure in &outcome.failures {
        lines.push(format!("  podman failure: {failure}"));
    }
    return lines;
}

/// The tests of where the age rule meets a pass.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so the module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "lean_age_pass_tests.rs"]
mod lean_age_pass_tests;
