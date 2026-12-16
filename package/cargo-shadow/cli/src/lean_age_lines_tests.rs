//! The tests of the age rule where a pass meets it:
//! the lines a pass and a dry run print for one unit,
//! and the status-change floor on the two rules the cleanup already has.
//! Why:
//! A person reading the journal has to know which unit went,
//! which of its two times decided,
//! how old that time read,
//! and what would have kept it,
//! and the floor has to read on the sweep and the size cap as well,
//! because a copied tree's units count as fresh for a bar after the copy.

/// Paths and times.
use std::{
    path::{
        Path,
        PathBuf,
    },
    time::Duration,
};

/// The age rule,
/// the sweep,
/// the cap,
/// and the note a removal carries.
use crate::lean_age_plan::{
    AgeRule,
    removal_note,
};
use crate::lean_identity::{
    Deadline,
    FileTimes,
};
use crate::lean_policy::{
    DAY_SECONDS,
    UNIT_AGE_BAR_SECONDS,
};
use crate::lean_size_caps::SizeCap;
use crate::lean_sweep_plan::OlderCompilerSweep;
use crate::lean_test_support::{
    DAY,
    HOUR,
    NOW,
    add_old_unit,
    add_old_unit_as_written,
    length_bytes,
    make_profile,
    real_environment,
    state_the_times,
};
use crate::lean_unit_reader::{
    Unit,
    read_profile,
};
use crate::lean_unit_removal::{
    Planner,
    ProfileOutcome,
    Removals,
    apply_removals,
};
use crate::test_scratch::scratch;

/// The compiler of the units of these tests.
const COMPILER: u64 = 111;

/// A later compiler,
/// which is what makes the sweep have anything to remove.
const A_LATER_COMPILER: u64 = 222;

/// The grace period of these tests.
const GRACE: i64 = DAY;

/// Applies the age rule for real and keeps the lines,
/// with reads first seen recorded long enough ago for the bar to have passed.
fn by_age_reporting(
    profile: &Path,
    dry_run: bool,
) -> (ProfileOutcome, Vec<String>) {
    let mut log: Vec<String> = Vec::new();
    let outcome: ProfileOutcome = apply_removals(
        profile,
        &AgeRule {
            recorded_since: Some(NOW - 2 * UNIT_AGE_BAR_SECONDS),
        },
        &real_environment(),
        NOW,
        dry_run,
        &Deadline::after(Duration::from_secs(60)),
        &mut log,
    );
    return (outcome, log);
}

/// A profile holding one unit nothing read for longer than the bar,
/// in the old layout.
fn one_old_unit(root: &Path) -> (PathBuf, Vec<PathBuf>) {
    let profile: PathBuf = make_profile(root, "debug");
    let paths: Vec<PathBuf> = add_old_unit(
        &profile,
        "alpha",
        "00000000000000aa",
        COMPILER,
        NOW - 9 * DAY,
    );
    state_the_times(
        &profile
            .join(".fingerprint")
            .join("alpha-00000000000000aa")
            .join("lib-alpha"),
        FileTimes {
            accessed: NOW - 5 * DAY,
            modified: NOW - 9 * DAY,
            changed: NOW - 4 * DAY,
        },
    );
    return (profile, paths);
}

#[test]
fn one_removal_line_says_the_unit_the_deciding_time_its_age_and_what_would_have_kept_it() {
    let root = scratch();
    let (profile, _paths) = one_old_unit(root.path());
    let (outcome, log) = by_age_reporting(&profile, false);
    assert_eq!(outcome.units, 1, "{outcome:?}");
    let line: &String = log
        .iter()
        .find(|line| return line.starts_with("removed unit alpha-00000000000000aa"))
        .expect("a removal line for the unit");
    // What: the line names the file that proved nothing read the unit.
    // Why: a person checks a removal against the file the rule read, and the unit's own name alone does not say which file that was.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(line).toContain('fingerprint/alpha-00000000000000aa/lib-alpha');
    // ```
    assert!(line.contains("lib-alpha"), "{line}");
    // What: the line says which of the two times decided.
    // Why: an access time reading old and a status-change time reading old are two different readings of a unit,
    // and the one that decided is the later of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(line).toContain('its status-change time reads 4.0 days old');
    // ```
    assert!(line.contains("status-change time decided"), "{line}");
    // What: the line says how old the deciding time read and gives the bar in days.
    // Why: a person compares the two numbers without a calculator.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(line).toContain('4.0 days old');
    // ```
    assert!(line.contains("4.0 days old"), "{line}");
    // What: the line says what would have kept the unit.
    // Why: a removal a person can see coming is one they can avoid by reading the unit, and the line has to say how.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(line).toContain('would have kept unit alpha-00000000000000aa');
    // ```
    assert!(
        line.contains("would have kept unit alpha-00000000000000aa"),
        "{line}"
    );
}

#[test]
fn a_dry_run_would_remove_line_names_the_same_unit_and_leaves_the_times_it_judged_alone() {
    let root = scratch();
    let (profile, paths) = one_old_unit(root.path());
    let judged: PathBuf = profile
        .join(".fingerprint")
        .join("alpha-00000000000000aa")
        .join("lib-alpha");
    let before: FileTimes = crate::lean_identity::file_times(&judged).expect("its times");
    let (_outcome, log) = by_age_reporting(&profile, true);
    let line: &String = log
        .iter()
        .find(|line| return line.starts_with("would remove unit alpha-00000000000000aa"))
        .expect("a would-remove line for the unit");
    // What: the dry run names the unit it would take, with the note the plan's own control relies on.
    // Why: the dry run is the answer a person reads before a real pass, so it says as much as the real one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(line).toContain('would have kept unit alpha-00000000000000aa');
    // ```
    assert!(
        line.contains("would have kept unit alpha-00000000000000aa"),
        "{line}"
    );
    assert!(paths.iter().all(|path| return path.exists()), "{paths:?}");
    // What: the dry run read every file of the unit and left the two times the rule judged exactly where they were.
    // Why: the pass's own read must not be the use the rule reads,
    // or every unit a pass looked at would read as used a moment ago.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(fileTimes(judged)).toEqual(before);
    // ```
    let after: FileTimes = crate::lean_identity::file_times(&judged).expect("its times");
    assert_eq!(
        after.accessed, before.accessed,
        "the access time of {judged:?}"
    );
    assert_eq!(
        after.changed, before.changed,
        "the status-change time of {judged:?}"
    );
}

#[test]
fn no_pass_opens_the_file_the_age_rule_reads() {
    // What: the file the age rule reads is a pipe,
    // so a pass that opened it would wait for the other end that nothing holds,
    // and the pass answers inside the fixture's deadline instead.
    // Why:
    // "the file whose access time the rule reads must be one no pass reads",
    // and a pipe is the one file whose open cannot be had by accident:
    // a read of a regular file leaves a mark this host's file system does not record,
    // while a read of a pipe either answers or waits, and waiting is what the control catches.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const profile = makeProfile(root, 'debug'); addOldUnit(profile, 'piped', '00000000000000ff', COMPILER, NOW - 9 * DAY);
    // rmSync(hashFile); makePipe(hashFile);
    // const [dryOutcome] = within(() => byAgeReporting(profile, true));
    // const [realOutcome] = within(() => byAgeReporting(profile, false));
    // ```
    let root = scratch();
    let profile: PathBuf = make_profile(root.path(), "debug");
    add_old_unit(
        &profile,
        "piped",
        "00000000000000ff",
        COMPILER,
        NOW - 9 * DAY,
    );
    let judged: PathBuf = profile
        .join(".fingerprint")
        .join("piped-00000000000000ff")
        .join("lib-piped");
    std::fs::remove_file(&judged).expect("remove the regular hash file");
    crate::lean_test_support::make_pipe(&judged);
    let dry: (ProfileOutcome, Vec<String>) = crate::lean_test_support::within(move || {
        return by_age_reporting(&profile, true);
    });
    assert_eq!(dry.0.units, 1, "{:?}", dry.0);
    // What: the real pass removes the unit without ever opening the pipe.
    // Why: the removal renames and deletes the paths of a unit and reads none of them,
    // and the age rule already has its two times from the reader's listing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const real = within(() => byAgeReporting(profile, false));
    // expect(real[0].units).toBe(1);
    // ```
    let root_again = scratch();
    let profile_again: PathBuf = make_profile(root_again.path(), "debug");
    let again: Vec<PathBuf> = add_old_unit(
        &profile_again,
        "piped",
        "00000000000000ff",
        COMPILER,
        NOW - 9 * DAY,
    );
    let judged_again: PathBuf = profile_again
        .join(".fingerprint")
        .join("piped-00000000000000ff")
        .join("lib-piped");
    std::fs::remove_file(&judged_again).expect("remove the regular hash file");
    crate::lean_test_support::make_pipe(&judged_again);
    let real: (ProfileOutcome, Vec<String>) = crate::lean_test_support::within(move || {
        return by_age_reporting(&profile_again, false);
    });
    assert_eq!(real.0.units, 1, "{:?}", real.0);
    assert!(again.iter().all(|path| return !path.exists()), "{again:?}");
}

#[test]
fn the_status_change_floor_reads_on_the_older_compiler_sweep() {
    let root = scratch();
    let profile: PathBuf = make_profile(root.path(), "debug");
    // What: one unit of an older compiler whose modification time is a month old,
    // and whose status-change time is an hour old.
    // Why: the chosen floor is the newer of the time the rule reads today and the file's status-change time,
    // so a unit a copy touched an hour ago is inside the grace period.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stale = addOldUnit(profile, 'alpha', '00000000000000aa', OLD, NOW - 30 * DAY);
    // stateTheTimes(join(profile, '.fingerprint', 'alpha-00000000000000aa', 'invoked.timestamp'), { accessed: NOW - 30 * DAY, modified: NOW - 30 * DAY, changed: NOW - HOUR });
    // addOldUnit(profile, 'beta', '00000000000000bb', A_LATER_COMPILER, NOW - HOUR);
    // ```
    let stale: Vec<PathBuf> = add_old_unit(
        &profile,
        "alpha",
        "00000000000000aa",
        COMPILER,
        NOW - 30 * DAY,
    );
    state_the_times(
        &profile
            .join(".fingerprint")
            .join("alpha-00000000000000aa")
            .join("invoked.timestamp"),
        FileTimes {
            accessed: NOW - 30 * DAY,
            modified: NOW - 30 * DAY,
            changed: NOW - HOUR,
        },
    );
    let _current: Vec<PathBuf> = add_old_unit(
        &profile,
        "beta",
        "00000000000000bb",
        A_LATER_COMPILER,
        NOW - HOUR,
    );
    let mut log: Vec<String> = Vec::new();
    let outcome: ProfileOutcome = apply_removals(
        &profile,
        &OlderCompilerSweep {
            grace_seconds: GRACE,
        },
        &real_environment(),
        NOW,
        false,
        &Deadline::after(Duration::from_secs(60)),
        &mut log,
    );
    // What: the sweep keeps the unit because its status-change time is inside the grace period.
    // Why: a `cp --archive` of a tree keeps the origin's modification time and moves the status-change time to the copy,
    // so without the floor a copied tree's units would go at the first pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(outcome.units).toBe(0);
    // ```
    assert_eq!(outcome.units, 0, "{outcome:?} {log:?}");
    assert!(stale.iter().all(|path| return path.exists()), "{stale:?}");
}

#[test]
fn the_status_change_floor_reads_on_the_size_cap() {
    let root = scratch();
    let profile: PathBuf = make_profile(root.path(), "debug");
    let copied: Vec<PathBuf> = add_old_unit(
        &profile,
        "alpha",
        "00000000000000cc",
        COMPILER,
        NOW - 9 * DAY,
    );
    // What: a unit whose modification time is nine days old and whose status-change time is an hour old.
    // Why: the cap evicts oldest first and never evicts an entry touched within the grace period,
    // and the floor makes the status-change time the one it reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // stateTheTimes(join(profile, '.fingerprint', 'alpha-00000000000000cc', 'invoked.timestamp'), { accessed: NOW - 9 * DAY, modified: NOW - 9 * DAY, changed: NOW - HOUR });
    // ```
    state_the_times(
        &profile
            .join(".fingerprint")
            .join("alpha-00000000000000cc")
            .join("invoked.timestamp"),
        FileTimes {
            accessed: NOW - 9 * DAY,
            modified: NOW - 9 * DAY,
            changed: NOW - HOUR,
        },
    );
    let mut log: Vec<String> = Vec::new();
    let outcome: ProfileOutcome = apply_removals(
        &profile,
        &SizeCap {
            cap_bytes: 0,
            grace_seconds: GRACE,
            deadline: Deadline::after(Duration::from_secs(60)),
            count_bytes: length_bytes,
        },
        &real_environment(),
        NOW,
        false,
        &Deadline::after(Duration::from_secs(60)),
        &mut log,
    );
    assert_eq!(outcome.units, 0, "{outcome:?} {log:?}");
    assert!(copied.iter().all(|path| return path.exists()), "{copied:?}");
}

#[test]
fn the_reader_reads_the_floor_of_a_real_file() {
    // What: no time is stated here,
    // so the reader answers the file system's own status-change time,
    // and the fixture dates the unit's own invoked file nine days back.
    // Why: the floor is a file system fact a fixture cannot make old,
    // and this arm shows the reader takes it from the file:
    // the modification time reads nine days old and the status-change time reads a moment ago,
    // so the later of the two is the one the two rules that already read a time now read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const profile = makeProfile(root, 'debug'); const paths = addOldUnitAsWritten(profile, 'real', '00000000000000dd', COMPILER, realNow - 9 * DAY);
    // const read = readProfile(profile);
    // ```
    let root = scratch();
    let profile: PathBuf = make_profile(root.path(), "debug");
    let real_now: i64 = crate::lean_identity::now_seconds();
    let paths: Vec<PathBuf> = add_old_unit_as_written(
        &profile,
        "real",
        "00000000000000dd",
        COMPILER,
        real_now - 9 * DAY,
    );
    let invoked_file: PathBuf = paths[0].join("invoked.timestamp");
    let written: FileTimes = crate::lean_identity::file_times(&invoked_file).expect("its times");
    assert_eq!(written.modified, real_now - 9 * DAY, "{written:?}");
    assert!(written.changed > written.modified, "{written:?}");
    let units = match read_profile(&profile, &Deadline::after(Duration::from_secs(60))) {
        crate::lean_unit_reader::ProfileRead::Known(found) => found,
        crate::lean_unit_reader::ProfileRead::Unknown(why) => panic!("known layout: {why}"),
        crate::lean_unit_reader::ProfileRead::Cut => panic!("the read had time to finish"),
    };
    let unit: &Unit = units.units.first().expect("one unit");
    // What: the read time is the later of the invoked file's modification time and its status-change time.
    // Why: a unit whose file was written a moment ago reads as a moment old whatever its modification time says.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(unit.invoked).toBe(Math.max(written.modified, written.changed));
    // ```
    assert_eq!(
        unit.invoked,
        written.modified.max(written.changed),
        "{unit:?}"
    );
    assert_eq!(unit.invoked, written.changed, "{unit:?}");
}

#[test]
fn a_unit_note_names_the_file_and_the_age_of_the_deciding_time() {
    let root = scratch();
    let (profile, _paths) = one_old_unit(root.path());
    let units = match read_profile(&profile, &Deadline::after(Duration::from_secs(60))) {
        crate::lean_unit_reader::ProfileRead::Known(found) => found,
        crate::lean_unit_reader::ProfileRead::Unknown(why) => panic!("known layout: {why}"),
        crate::lean_unit_reader::ProfileRead::Cut => panic!("the read had time to finish"),
    };
    let unit: &Unit = units.units.first().expect("one unit");
    let use_file = unit
        .last_use
        .as_ref()
        .expect("a file a reusing build reads");
    let note: String = removal_note(unit, use_file, NOW);
    assert!(note.contains("lib-alpha"), "{note}");
    // What: four days is the later of the two stated times, and the note says so in days.
    // Why: the note is the line a person reads, so its number is the one the decision used.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(note).toContain('4.0 days');
    // ```
    assert!(note.contains("4.0 days"), "{note}");
}

#[test]
fn the_plan_keeps_a_unit_the_bar_does_not_reach_and_says_nothing_about_it() {
    let root = scratch();
    let profile: PathBuf = make_profile(root.path(), "debug");
    add_old_unit(
        &profile,
        "fresh",
        "00000000000000ee",
        COMPILER,
        NOW - 9 * DAY,
    );
    state_the_times(
        &profile
            .join(".fingerprint")
            .join("fresh-00000000000000ee")
            .join("lib-fresh"),
        FileTimes {
            accessed: NOW - DAY_SECONDS / 2,
            modified: NOW - 9 * DAY,
            changed: NOW - DAY_SECONDS / 2,
        },
    );
    let units = match read_profile(&profile, &Deadline::after(Duration::from_secs(60))) {
        crate::lean_unit_reader::ProfileRead::Known(found) => found,
        crate::lean_unit_reader::ProfileRead::Unknown(why) => panic!("known layout: {why}"),
        crate::lean_unit_reader::ProfileRead::Cut => panic!("the read had time to finish"),
    };
    let plan: Removals = AgeRule {
        recorded_since: Some(NOW - 2 * UNIT_AGE_BAR_SECONDS),
    }
    .plan(&units, NOW);
    assert!(plan.units.is_empty(), "{plan:?}");
    assert!(plan.unit_notes.is_empty(), "{plan:?}");
    assert!(plan.reason.contains("bar of"), "{}", plan.reason);
}
