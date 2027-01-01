//! The tests of the units pass memory:
//! an unchanged world is not read again,
//! a changed directory,
//! a due unit,
//! a full drive and changed pins are still read,
//! and a damaged record only means reading again.

use std::{
    fs,
    path::{
        Path,
        PathBuf,
    },
};

use crate::lean_clock::Judgement;
use crate::lean_identity::Deadline;
use crate::lean_policy::{
    MAX_PAUSE_BETWEEN_PASSES_SECONDS,
    PAUSE_BETWEEN_PASSES_SECONDS,
    UNIT_AGE_BAR_SECONDS,
    pause_after_pass_seconds,
    service_sleep_after_pass_seconds,
};
use crate::lean_run::unit_profile_listing::ProfilePlace;
use crate::lean_run_steps::{
    UnitsPass,
    UnitsTriggers,
    sweep_and_cap_with,
};
use crate::lean_test_support::{
    DAY,
    HOUR,
    NOW,
    add_old_unit,
    make_profile,
    real_environment,
    state_the_times,
    the_same_three_times,
};
use crate::lean_units_memory::{
    UNITS_MEMORY_FILE_NAME,
    UNITS_MEMORY_HEADER,
    UnitsMemory,
    profile_key,
    read_memory,
    save_memory,
};
use crate::test_scratch::a_folder_whose_mount_records_reads::in_a_folder_whose_mount_records_reads;
use crate::test_scratch::scratch;
use crate::test_scratch::stated_state_directory::own;

/// The older compiler of these fixtures.
const OLD_COMPILER: u64 = 111;

/// The newer compiler of these fixtures.
const NEW_COMPILER: u64 = 222;

/// Sets the pass clock of this thread to one second.
fn at(now: i64) {
    crate::lean_clock::install(Some(Judgement {
        now,
        skew: 0,
        keeps_everything: false,
        lines: Vec::new(),
    }));
}

/// Runs the pass over one profile with the clock at `now`.
fn pass(
    profile: &Path,
    cap: u64,
    state: &Path,
    now: i64,
    triggers: &UnitsTriggers,
) -> UnitsPass {
    at(now);
    let profiles: Vec<(PathBuf, u64, ProfilePlace)> =
        vec![(profile.to_path_buf(), cap, ProfilePlace::Checkout)];
    return sweep_and_cap_with(
        &profiles,
        None,
        Some(state),
        false,
        &Deadline::after(std::time::Duration::from_secs(60)),
        &real_environment(),
        triggers,
    );
}

#[test]
fn a_second_pass_over_an_unchanged_world_reads_none_of_it() {
    let _own_state = own();
    let root = scratch();
    let profile: PathBuf = make_profile(root.path(), "debug");
    add_old_unit(
        &profile,
        "alpha",
        "00000000000000aa",
        NEW_COMPILER,
        NOW - HOUR,
    );
    let state: PathBuf = root.path().join("state");
    fs::create_dir_all(&state).expect("state");
    let first: UnitsPass = pass(&profile, u64::MAX, &state, NOW, &UnitsTriggers::default());
    assert_eq!(first.read, 1, "{:?}", first.lines);
    assert_eq!(first.remembered, 0);
    let second: UnitsPass = pass(&profile, u64::MAX, &state, NOW, &UnitsTriggers::default());
    assert_eq!(
        second.read, 0,
        "the unchanged profile directory was read again: {:?}",
        second.lines
    );
    assert_eq!(second.remembered, 1);
    assert_eq!(second.judged, 1);
}

#[test]
fn a_changed_profile_directory_is_read_and_its_older_compiler_unit_removed() {
    let _own_state = own();
    let root = scratch();
    let profile: PathBuf = make_profile(root.path(), "debug");
    add_old_unit(
        &profile,
        "beta",
        "00000000000000bb",
        NEW_COMPILER,
        NOW - HOUR,
    );
    let state: PathBuf = root.path().join("state");
    fs::create_dir_all(&state).expect("state");
    let first: UnitsPass = pass(&profile, u64::MAX, &state, NOW, &UnitsTriggers::default());
    assert_eq!(first.read, 1);
    let skipped: UnitsPass = pass(&profile, u64::MAX, &state, NOW, &UnitsTriggers::default());
    assert_eq!(skipped.read, 0);
    let stale: Vec<PathBuf> = add_old_unit(
        &profile,
        "alpha",
        "00000000000000aa",
        OLD_COMPILER,
        NOW - 10 * DAY,
    );
    let changed: UnitsPass = pass(&profile, u64::MAX, &state, NOW, &UnitsTriggers::default());
    assert_eq!(changed.read, 1, "{:?}", changed.lines);
    assert!(
        stale.iter().all(|path| return !path.exists()),
        "the stale unit of the changed directory stayed: {:?}",
        changed.lines
    );
}

#[test]
fn a_unit_of_an_older_compiler_is_found_in_the_pass_that_owes_it() {
    let _own_state = own();
    let root = scratch();
    let profile: PathBuf = make_profile(root.path(), "debug");
    let stale: Vec<PathBuf> = add_old_unit(
        &profile,
        "alpha",
        "00000000000000aa",
        OLD_COMPILER,
        NOW - crate::lean_policy::GRACE_SECONDS + 100,
    );
    add_old_unit(
        &profile,
        "beta",
        "00000000000000bb",
        NEW_COMPILER,
        NOW - HOUR,
    );
    let state: PathBuf = root.path().join("state");
    fs::create_dir_all(&state).expect("state");
    let first: UnitsPass = pass(&profile, u64::MAX, &state, NOW, &UnitsTriggers::default());
    assert_eq!(first.read, 1);
    assert!(stale.iter().all(|path| return path.exists()));
    let skipped: UnitsPass = pass(&profile, u64::MAX, &state, NOW, &UnitsTriggers::default());
    assert_eq!(
        skipped.read, 0,
        "the unit's grace time has not passed yet: {:?}",
        skipped.lines
    );
    let due: UnitsPass = pass(
        &profile,
        u64::MAX,
        &state,
        NOW + 102,
        &UnitsTriggers::default(),
    );
    assert_eq!(due.read, 1, "{:?}", due.lines);
    assert!(
        stale.iter().all(|path| return !path.exists()),
        "the unit whose grace time passed was not removed: {:?}",
        due.lines
    );
}

#[test]
fn a_unit_past_its_age_is_found_in_the_pass_that_owes_it() {
    let _own_state = own();
    let root: tempfile::TempDir = scratch();
    let build: PathBuf = root.path().join("build");
    fs::create_dir_all(&build).expect("a build folder");
    if !in_a_folder_whose_mount_records_reads(&build) {
        return;
    }
    let state: PathBuf = root.path().join("state");
    fs::create_dir_all(&state).expect("state");
    let (mount, _recording) =
        crate::lean_age_record::recording_of(&build).expect("a mount holds it");
    crate::lean_age_record::save_record(
        &state,
        &crate::lean_age_record::AccessRecord {
            mount,
            since: Some(NOW - 10 * UNIT_AGE_BAR_SECONDS),
        },
    )
    .expect("save the access record");
    let profile: PathBuf = make_profile(&root.path().join("tree"), "debug");
    let paths: Vec<PathBuf> = add_old_unit(
        &profile,
        "alpha",
        "00000000000000aa",
        NEW_COMPILER,
        NOW - DAY,
    );
    state_the_times(
        &profile
            .join(".fingerprint")
            .join("alpha-00000000000000aa")
            .join("lib-alpha"),
        the_same_three_times(NOW - UNIT_AGE_BAR_SECONDS),
    );
    at(NOW);
    let profiles: Vec<(PathBuf, u64, ProfilePlace)> =
        vec![(profile.clone(), u64::MAX, ProfilePlace::Shared)];
    let first: UnitsPass = sweep_and_cap_with(
        &profiles,
        Some(&build),
        Some(&state),
        false,
        &Deadline::after(std::time::Duration::from_secs(60)),
        &real_environment(),
        &UnitsTriggers::default(),
    );
    assert_eq!(first.read, 1, "{:?}", first.lines);
    assert!(paths.iter().all(|path| return path.exists()));
    at(NOW);
    let skipped: UnitsPass = sweep_and_cap_with(
        &profiles,
        Some(&build),
        Some(&state),
        false,
        &Deadline::after(std::time::Duration::from_secs(60)),
        &real_environment(),
        &UnitsTriggers::default(),
    );
    assert_eq!(skipped.read, 0, "{:?}", skipped.lines);
    at(NOW + 2);
    let due: UnitsPass = sweep_and_cap_with(
        &profiles,
        Some(&build),
        Some(&state),
        false,
        &Deadline::after(std::time::Duration::from_secs(60)),
        &real_environment(),
        &UnitsTriggers::default(),
    );
    assert_eq!(due.read, 1, "{:?}", due.lines);
    assert!(
        paths.iter().all(|path| return !path.exists()),
        "the unit past its age was not removed: {:?}",
        due.lines
    );
}

#[test]
fn a_full_drive_reads_the_unchanged_profile_directory_again() {
    let _own_state = own();
    let root = scratch();
    let profile: PathBuf = make_profile(root.path(), "debug");
    add_old_unit(
        &profile,
        "alpha",
        "00000000000000aa",
        NEW_COMPILER,
        NOW - HOUR,
    );
    let state: PathBuf = root.path().join("state");
    fs::create_dir_all(&state).expect("state");
    let first: UnitsPass = pass(&profile, u64::MAX, &state, NOW, &UnitsTriggers::default());
    assert_eq!(first.read, 1);
    let skipped: UnitsPass = pass(&profile, u64::MAX, &state, NOW, &UnitsTriggers::default());
    assert_eq!(skipped.read, 0);
    let short: UnitsTriggers = UnitsTriggers {
        pins_digest: None,
        room_short: true,
    };
    let forced: UnitsPass = pass(&profile, u64::MAX, &state, NOW, &short);
    assert_eq!(
        forced.read, 1,
        "a short drive put the pass off: {:?}",
        forced.lines
    );
}

#[test]
fn changed_pinned_compilers_read_the_unchanged_profile_directory_again() {
    let _own_state = own();
    let root = scratch();
    let profile: PathBuf = make_profile(root.path(), "debug");
    add_old_unit(
        &profile,
        "alpha",
        "00000000000000aa",
        NEW_COMPILER,
        NOW - HOUR,
    );
    let state: PathBuf = root.path().join("state");
    fs::create_dir_all(&state).expect("state");
    let one: UnitsTriggers = UnitsTriggers {
        pins_digest: Some(String::from("one")),
        room_short: false,
    };
    let first: UnitsPass = pass(&profile, u64::MAX, &state, NOW, &one);
    assert_eq!(first.read, 1);
    let skipped: UnitsPass = pass(&profile, u64::MAX, &state, NOW, &one);
    assert_eq!(skipped.read, 0);
    let two: UnitsTriggers = UnitsTriggers {
        pins_digest: Some(String::from("two")),
        room_short: false,
    };
    let forced: UnitsPass = pass(&profile, u64::MAX, &state, NOW, &two);
    assert_eq!(forced.read, 1, "{:?}", forced.lines);
}

#[test]
fn a_damaged_memory_file_changes_no_judgement() {
    let _own_state = own();
    let root = scratch();
    let profile: PathBuf = make_profile(root.path(), "debug");
    let stale: Vec<PathBuf> = add_old_unit(
        &profile,
        "alpha",
        "00000000000000aa",
        OLD_COMPILER,
        NOW - 10 * DAY,
    );
    add_old_unit(
        &profile,
        "beta",
        "00000000000000bb",
        NEW_COMPILER,
        NOW - HOUR,
    );
    let state: PathBuf = root.path().join("state");
    fs::create_dir_all(&state).expect("state");
    let mut memory: UnitsMemory = UnitsMemory {
        last_full: Some(NOW),
        pins_digest: None,
        ..UnitsMemory::default()
    };
    memory.entries.insert(
        profile.clone(),
        crate::lean_units_memory::Remembered {
            key: profile_key(&profile),
            next_due: i64::MAX,
        },
    );
    save_memory(&state, &memory).expect("save memory");
    let skipped: UnitsPass = pass(&profile, u64::MAX, &state, NOW, &UnitsTriggers::default());
    assert_eq!(skipped.read, 0);
    assert!(stale.iter().all(|path| return path.exists()));
    fs::write(
        state.join(UNITS_MEMORY_FILE_NAME),
        format!("{UNITS_MEMORY_HEADER}\nprofile broken\n"),
    )
    .expect("damage");
    let (read, notes) = read_memory(&state);
    assert!(read.entries.is_empty());
    assert!(
        notes.iter().any(|line| return line.contains("damaged")),
        "{notes:?}"
    );
    let judged: UnitsPass = pass(&profile, u64::MAX, &state, NOW, &UnitsTriggers::default());
    assert_eq!(judged.read, 1, "{:?}", judged.lines);
    assert!(
        stale.iter().all(|path| return !path.exists()),
        "the damaged memory kept a unit the judgement removes: {:?}",
        judged.lines
    );
}

#[test]
fn the_cheap_key_changes_when_a_unit_is_written() {
    let root = scratch();
    let profile: PathBuf = make_profile(root.path(), "debug");
    let before: String = profile_key(&profile);
    add_old_unit(
        &profile,
        "alpha",
        "00000000000000aa",
        NEW_COMPILER,
        NOW - HOUR,
    );
    let after: String = profile_key(&profile);
    assert_ne!(before, after, "the key did not notice a new unit");
}

#[test]
fn the_service_pause_follows_the_pass_cost_and_stays_minimum_when_room_is_short() {
    assert_eq!(
        pause_after_pass_seconds(0, false),
        PAUSE_BETWEEN_PASSES_SECONDS
    );
    assert_eq!(pause_after_pass_seconds(60, false), 9 * 60);
    assert_eq!(
        pause_after_pass_seconds(600, false),
        MAX_PAUSE_BETWEEN_PASSES_SECONDS,
        "a ten-minute pass is bounded by the quarter-hour pause"
    );
    assert_eq!(
        pause_after_pass_seconds(1_800, false),
        MAX_PAUSE_BETWEEN_PASSES_SECONDS,
        "a half-hour pass must not pause longer than the quarter-hour bound"
    );
    assert_eq!(
        pause_after_pass_seconds(600, true),
        PAUSE_BETWEEN_PASSES_SECONDS
    );
    assert_eq!(
        service_sleep_after_pass_seconds(60, false),
        9 * 60 - PAUSE_BETWEEN_PASSES_SECONDS
    );
    assert_eq!(service_sleep_after_pass_seconds(600, false), 14 * 60);
    assert_eq!(service_sleep_after_pass_seconds(1_800, false), 14 * 60);
    assert_eq!(service_sleep_after_pass_seconds(600, true), 0);
}

#[test]
fn a_missing_memory_file_reads_as_an_empty_memory_and_never_fails() {
    let root = scratch();
    let state: PathBuf = root.path().join("state");
    fs::create_dir_all(&state).expect("state");
    let (read, notes) = read_memory(&state);
    assert!(read.entries.is_empty(), "{read:?}");
    assert!(read.last_full.is_none());
    assert!(notes.is_empty(), "{notes:?}");
    fs::write(state.join(UNITS_MEMORY_FILE_NAME), UNITS_MEMORY_HEADER).expect("empty record");
    let (also_read, also_notes) = read_memory(&state);
    assert!(also_read.entries.is_empty());
    assert!(also_notes.is_empty(), "{also_notes:?}");
}
