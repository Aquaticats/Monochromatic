//! The tests of the age rule:
//! a unit whose access time is a day and a quarter old is kept,
//! a unit whose access and status-change times are both older than the bar goes whole,
//! a unit whose access time is old and whose status-change time is inside the bar stays,
//! and the same three for a unit in the old layout.
//! Why:
//! The bar is the owner's day plus the window `relatime` may hide a read behind,
//! so an access time between the two proves nothing and must not remove anything,
//! and a unit no reusing build reads a file of is kept with a line that says so.

/// Paths and times.
use std::{
    path::{
        Path,
        PathBuf,
    },
    time::Duration,
};

use crate::lean_age_plan::AgeRule;
/// The three times of a file,
/// and them as one moment.
use crate::lean_identity::{
    Deadline,
    FileTimes,
};
use crate::lean_policy::{
    DAY_SECONDS,
    UNIT_AGE_BAR_SECONDS,
};
use crate::lean_test_support::{
    DAY,
    HOUR,
    NOW,
    add_new_unit,
    add_old_unit,
    add_old_unit_as_written,
    forget_stated_times,
    make_profile,
    real_environment,
    state_the_times,
};
use crate::lean_unit_removal::{
    ProfileOutcome,
    apply_removals,
};
use crate::test_scratch::scratch;

/// The compiler of the units of these tests.
const COMPILER: u64 = 111;

/// Thirty hours:
/// a day and a quarter,
/// which is the age the plan's own case names for an access time that must keep a unit.
const THIRTY_HOURS: i64 = DAY + 6 * HOUR;

/// Applies the age rule for real to one profile directory,
/// with reads first seen recorded long enough ago for the bar to have passed.
fn by_age(profile: &Path) -> (ProfileOutcome, Vec<String>) {
    let mut log: Vec<String> = Vec::new();
    let outcome: ProfileOutcome = apply_removals(
        profile,
        &AgeRule {
            recorded_since: Some(NOW - 2 * UNIT_AGE_BAR_SECONDS),
        },
        &real_environment(),
        NOW,
        false,
        &Deadline::after(Duration::from_secs(60)),
        &mut log,
    );
    return (outcome, log);
}

#[test]
fn a_unit_read_within_the_bar_stays_and_one_nothing_read_for_longer_goes_whole() {
    // What: the two times of the first unit are a day and an hour old,
    // which is inside the bar of two days,
    // so it may have been read an hour ago.
    // Why: `relatime` records at most one read a day,
    // so an access time this young cannot prove anything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const young = NOW - AN_HOUR_ABOVE_A_DAY;
    // ```
    let young: i64 = NOW - THIRTY_HOURS;
    let root = scratch();
    let profile: PathBuf = make_profile(root.path(), "debug");
    let kept: Vec<PathBuf> = add_old_unit(
        &profile,
        "young",
        "00000000000000a1",
        COMPILER,
        NOW - 9 * DAY,
    );
    let gone: Vec<PathBuf> = add_old_unit(
        &profile,
        "gone",
        "00000000000000b2",
        COMPILER,
        NOW - 9 * DAY,
    );
    state_the_times(
        &profile
            .join(".fingerprint")
            .join("young-00000000000000a1")
            .join("lib-young"),
        FileTimes {
            accessed: young,
            modified: young,
            changed: young,
        },
    );
    // What: the second unit's two times are both older than the bar.
    // Why: nothing read it for longer than the bar and nothing changed its metadata either.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // stateTheTimes(goneHashFile, { accessed: NOW - 5 * DAY, modified: NOW - 9 * DAY, changed: NOW - 4 * DAY });
    // ```
    let long_ago: i64 = NOW - 4 * DAY;
    state_the_times(
        &profile
            .join(".fingerprint")
            .join("gone-00000000000000b2")
            .join("lib-gone"),
        FileTimes {
            accessed: NOW - 5 * DAY,
            modified: NOW - 9 * DAY,
            changed: long_ago,
        },
    );
    let (outcome, log) = by_age(&profile);
    assert_eq!(outcome.units, 1, "{outcome:?} {log:?}");
    assert!(kept.iter().all(|path| return path.exists()), "{kept:?}");
    assert!(gone.iter().all(|path| return !path.exists()), "{gone:?}");
}

#[test]
fn a_unit_whose_access_time_is_old_and_whose_status_change_is_inside_the_bar_stays() {
    let root = scratch();
    let profile: PathBuf = make_profile(root.path(), "debug");
    let paths: Vec<PathBuf> = add_old_unit(
        &profile,
        "copied",
        "00000000000000c3",
        COMPILER,
        NOW - 9 * DAY,
    );
    // What: the access time is older than the bar and the status-change time is an hour old.
    // Why: a copy or a `chmod` moves the status-change time and leaves the access time as it was,
    // and the chosen floor keeps a unit whose status-change time is inside the bar.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // stateTheTimes(hashFile, { accessed: NOW - 5 * DAY, modified: NOW - 9 * DAY, changed: NOW - HOUR });
    // ```
    state_the_times(
        &profile
            .join(".fingerprint")
            .join("copied-00000000000000c3")
            .join("lib-copied"),
        FileTimes {
            accessed: NOW - 5 * DAY,
            modified: NOW - 9 * DAY,
            changed: NOW - HOUR,
        },
    );
    let (outcome, _log) = by_age(&profile);
    assert_eq!(outcome.units, 0, "{outcome:?}");
    assert!(paths.iter().all(|path| return path.exists()), "{paths:?}");
}

#[test]
fn a_unit_of_the_new_layout_goes_whole_when_its_two_times_are_both_older_than_the_bar() {
    let root = scratch();
    let profile: PathBuf = make_profile(root.path(), "debug");
    let unit: PathBuf = add_new_unit(
        &profile,
        "newer",
        "00000000000000d4",
        COMPILER,
        NOW - 9 * DAY,
    );
    state_the_times(
        &unit.join("fingerprint").join("lib-newer"),
        FileTimes {
            accessed: NOW - 5 * DAY,
            modified: NOW - 9 * DAY,
            changed: NOW - 4 * DAY,
        },
    );
    let (kept_arm, _log) = by_age(&profile);
    assert_eq!(kept_arm.units, 1, "{kept_arm:?}");
    // What: the whole unit directory is gone, `fingerprint/` and `out/` with it.
    // Why: a removal takes a unit whole, so failure 2 of the plan's four cannot be produced.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(existsSync(unit)).toBe(false);
    // ```
    assert!(!unit.exists(), "{}", unit.display());
}

#[test]
fn a_unit_no_reusing_build_reads_a_file_of_is_kept_and_the_line_says_so() {
    let root = scratch();
    let profile: PathBuf = make_profile(root.path(), "debug");
    let paths: Vec<PathBuf> = add_old_unit(
        &profile,
        "nofile",
        "00000000000000e5",
        COMPILER,
        NOW - 9 * DAY,
    );
    // What: the extensionless hash file is gone, so nothing of this unit is a file a reusing build reads.
    // Why: without such a file no read can be seen, and an age rule that guessed would remove a unit a build may use every day.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rmSync(join(profile, '.fingerprint', 'nofile-00000000000000e5', 'lib-nofile'));
    // ```
    std::fs::remove_file(
        profile
            .join(".fingerprint")
            .join("nofile-00000000000000e5")
            .join("lib-nofile"),
    )
    .expect("remove the hash file");
    let (outcome, log) = by_age(&profile);
    assert_eq!(outcome.units, 0, "{outcome:?}");
    assert_eq!(outcome.without_a_use_file, 1, "{outcome:?}");
    assert!(paths.iter().all(|path| return path.exists()), "{paths:?}");
    // What: the line names the unit it kept and why its age could not be judged.
    // Why: a person reading the journal must be able to tell a kept unit from one nothing looked at.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(log.join('\n')).toContain('kept unit nofile-00000000000000e5');
    // ```
    assert!(
        log.iter()
            .any(|line| return line.starts_with("kept unit nofile-00000000000000e5")),
        "{log:?}"
    );
}

#[test]
fn nothing_is_removed_by_age_until_the_bar_has_passed_since_reads_were_first_seen_recorded() {
    let root = scratch();
    let profile: PathBuf = make_profile(root.path(), "debug");
    let paths: Vec<PathBuf> = add_old_unit(
        &profile,
        "ancient",
        "00000000000000f6",
        COMPILER,
        NOW - 40 * DAY,
    );
    state_the_times(
        &profile
            .join(".fingerprint")
            .join("ancient-00000000000000f6")
            .join("lib-ancient"),
        FileTimes {
            accessed: NOW - 30 * DAY,
            modified: NOW - 40 * DAY,
            changed: NOW - 30 * DAY,
        },
    );
    // What: reads were first seen recorded an hour ago, so every access time on the folder predates that and proves nothing.
    // Why: the wait is the bar itself, and a rule that judged early would remove units a build read a minute before access times came on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waiting = applyRemovals(profile, { recordedSince: NOW - HOUR }, env, NOW, false, deadline, log);
    // ```
    let mut log: Vec<String> = Vec::new();
    let waiting: ProfileOutcome = apply_removals(
        &profile,
        &AgeRule {
            recorded_since: Some(NOW - HOUR),
        },
        &real_environment(),
        NOW,
        false,
        &Deadline::after(Duration::from_secs(60)),
        &mut log,
    );
    assert_eq!(waiting.units, 0, "{waiting:?}");
    assert_eq!(waiting.withheld, 1, "{waiting:?}");
    assert!(paths.iter().all(|path| return path.exists()), "{paths:?}");
}

#[test]
fn a_mount_that_records_no_read_removes_nothing_by_age() {
    let root = scratch();
    let profile: PathBuf = make_profile(root.path(), "debug");
    let paths: Vec<PathBuf> = add_old_unit(
        &profile,
        "silent",
        "0000000000000107",
        COMPILER,
        NOW - 40 * DAY,
    );
    let mut log: Vec<String> = Vec::new();
    let outcome: ProfileOutcome = apply_removals(
        &profile,
        &AgeRule {
            recorded_since: None,
        },
        &real_environment(),
        NOW,
        false,
        &Deadline::after(Duration::from_secs(60)),
        &mut log,
    );
    assert_eq!(outcome.units, 0, "{outcome:?}");
    assert_eq!(outcome.withheld, 1, "{outcome:?}");
    assert!(paths.iter().all(|path| return path.exists()), "{paths:?}");
}

#[test]
fn a_unit_whose_access_time_was_dated_back_is_kept_because_its_status_change_time_is_now() {
    // What: this arm reads the file system's own times, because the fixture stated none,
    // and it dates the judged file's access time five days back by the file system's own call.
    // Why: what real files can show is the third case:
    // `utimensat` moves the status-change time to now,
    // so the access time reads old while the floor reads a moment ago,
    // and the unit stays.
    // It also shows the positive control of this host's fixture file system:
    // a time set here is a time read back here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const profile = makeProfile(root, 'debug'); const paths = addOldUnitAsWritten(profile, 'real', '0000000000000118', COMPILER, NOW - 9 * DAY);
    // const judged = join(profile, '.fingerprint', 'real-0000000000000118', 'lib-real');
    // utimensat(judged, { atime: realNow - 5 * DAY, mtime: realNow - 5 * DAY });
    // const outcome = applyRemovals(profile, { recordedSince: realNow - 2 * BAR }, env, realNow, false, deadline, log);
    // ```
    forget_stated_times();
    let root = scratch();
    let profile: PathBuf = make_profile(root.path(), "debug");
    let paths: Vec<PathBuf> = add_old_unit_as_written(
        &profile,
        "real",
        "0000000000000118",
        COMPILER,
        NOW - 9 * DAY,
    );
    let judged: PathBuf = profile
        .join(".fingerprint")
        .join("real-0000000000000118")
        .join("lib-real");
    let real_now: i64 = crate::lean_identity::now_seconds();
    crate::lean_test_support::set_accessed(&judged, real_now - 5 * DAY);
    let before: FileTimes = crate::lean_identity::file_times(&judged).expect("its times");
    // What: the access time reads five days back and the status-change time reads now.
    // Why: this is the state no fixture can state for the modification side,
    // and it is the state the floor exists for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(realNow - before.accessed).toBeGreaterThan(4 * DAY);
    // expect(realNow - before.changed).toBeLessThan(DAY);
    // ```
    assert!(real_now - before.accessed > 4 * DAY, "{before:?}");
    assert!(real_now - before.changed < DAY, "{before:?}");
    let mut log: Vec<String> = Vec::new();
    let outcome: ProfileOutcome = apply_removals(
        &profile,
        &AgeRule {
            recorded_since: Some(real_now - 2 * UNIT_AGE_BAR_SECONDS),
        },
        &real_environment(),
        real_now,
        false,
        &Deadline::after(Duration::from_secs(60)),
        &mut log,
    );
    assert_eq!(outcome.units, 0, "{outcome:?} {log:?}");
    assert!(paths.iter().all(|path| return path.exists()), "{paths:?}");
}

#[test]
fn the_bar_is_the_owners_day_plus_the_window_relatime_may_hide_a_read_behind() {
    // What: the bar is the owner's day plus the manual's window,
    // so it is always longer than the day the owner named and never shorter.
    // Why: a bar written as one bare number would drift from both of its parts,
    // and a bar shorter than a day would remove a unit a build read within the day the owner protects.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(UNIT_AGE_BAR_SECONDS).toBe(DAY_SECONDS + RELATIME_WINDOW_SECONDS);
    // expect(UNIT_AGE_BAR_SECONDS).toBeGreaterThan(DAY_SECONDS);
    // ```
    assert_eq!(
        UNIT_AGE_BAR_SECONDS,
        DAY_SECONDS + crate::lean_policy::RELATIME_WINDOW_SECONDS
    );
    // What: `const { assert!(..) }` checks a fact of two constants once, when the test binary is compiled.
    // Why: the bar has to be longer than the day it protects, and a runtime assertion about two constants is only a slower copy of that.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!(UNIT_AGE_BAR_SECONDS > DAY_SECONDS)) throw new Error('the bar is shorter than the day');
    // ```
    const {
        assert!(UNIT_AGE_BAR_SECONDS > DAY_SECONDS);
    }
}
