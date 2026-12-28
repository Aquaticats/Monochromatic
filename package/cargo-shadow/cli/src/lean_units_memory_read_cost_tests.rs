//! The read cost of the units pass memory:
//! an unchanged profile with an unreadable fingerprint directory opens nothing,
//! and a profile changed by one rebuilt unit is opened once,
//! not once per rule.

use std::{
    fs,
    path::{
        Path,
        PathBuf,
    },
};

use crate::lean_clock::Judgement;
use crate::lean_identity::Deadline;
use crate::lean_run::unit_profile_listing::ProfilePlace;
use crate::lean_run_steps::{
    UnitsPass,
    UnitsTriggers,
    sweep_and_cap_with,
};
use crate::lean_test_support::{
    HOUR,
    NOW,
    add_old_unit,
    make_profile,
    real_environment,
    state_the_times,
    the_same_three_times,
};
use crate::test_scratch::scratch;
use crate::test_scratch::stated_state_directory::own;

const NEW_COMPILER: u64 = 222;
const PROFILE_ENV: &str = "CARGO_SHADOW_READ_COST_PROFILE";
const STATE_ENV: &str = "CARGO_SHADOW_READ_COST_STATE";
const EXPECT_READ_ENV: &str = "CARGO_SHADOW_READ_COST_EXPECT_READ";

fn at(now: i64) {
    crate::lean_clock::install(Some(Judgement {
        now,
        skew: 0,
        keeps_everything: false,
        lines: Vec::new(),
    }));
}

fn one_pass(
    profile: &Path,
    state: &Path,
) -> UnitsPass {
    at(NOW);
    let profiles: Vec<(PathBuf, u64, ProfilePlace)> =
        vec![(profile.to_path_buf(), u64::MAX, ProfilePlace::Checkout)];
    return sweep_and_cap_with(
        &profiles,
        None,
        Some(state),
        false,
        &Deadline::after(std::time::Duration::from_secs(60)),
        &real_environment(),
        &UnitsTriggers::default(),
    );
}

fn read_cost_fixture() {
    let Ok(profile_text) = std::env::var(PROFILE_ENV) else {
        return;
    };
    let profile: PathBuf = PathBuf::from(profile_text);
    let state: PathBuf = PathBuf::from(std::env::var(STATE_ENV).expect("the state folder"));
    let expected_text: String = std::env::var(EXPECT_READ_ENV).expect("the expected read count");
    if expected_text == "read_once" {
        let read = crate::lean_unit_reader::read_profile(
            &profile,
            &Deadline::after(std::time::Duration::from_secs(60)),
        );
        assert!(matches!(
            read,
            crate::lean_unit_reader::ProfileRead::Known(_)
        ));
        return;
    }
    let expected: usize = expected_text.parse().expect("a number");
    let pass: UnitsPass = one_pass(&profile, &state);
    assert_eq!(pass.read, expected, "{:?}", pass.lines);
}

#[test]
#[ignore]
fn read_cost_fixture_entry() {
    read_cost_fixture();
}

fn opens_in_profile(
    profile: &Path,
    state: &Path,
    scenario: &str,
    expect_read: &str,
) -> usize {
    let log_directory = scratch();
    let log: PathBuf = log_directory.path().join(format!("strace-{scenario}.log"));
    let status = std::process::Command::new("strace")
        .args([
            "-f",
            "-e",
            "trace=openat,open,newfstatat,statx,getdents64",
            "-o",
        ])
        .arg(&log)
        .arg(std::env::current_exe().expect("this test executable"))
        .args([
            "--ignored",
            "--exact",
            "lean_units_memory::lean_units_memory_read_cost_tests::read_cost_fixture_entry",
            "--nocapture",
        ])
        .env(PROFILE_ENV, profile)
        .env(STATE_ENV, state)
        .env(EXPECT_READ_ENV, expect_read)
        .status()
        .expect("strace runs the helper");
    assert!(status.success(), "{status:?}");
    let text: String = fs::read_to_string(&log).expect("the strace log");
    let shown: String = profile.display().to_string();
    return text
        .lines()
        .filter(|line| {
            return (line.contains("openat(") || line.contains("open("))
                && line.contains(&shown)
                && !crate::lean_lock_probe::LOCK_FILE_NAMES
                    .iter()
                    .any(|name| return line.contains(name));
        })
        .count();
}

#[test]
fn unchanged_and_one_rebuilt_unit_open_the_profile_once_or_not_at_all() {
    let _own_state = own();
    let root = scratch();
    let profile: PathBuf = make_profile(root.path(), "debug");
    for name in ["alpha", "beta"] {
        let hash = if name == "alpha" {
            "00000000000000aa"
        } else {
            "00000000000000bb"
        };
        add_old_unit(&profile, name, hash, NEW_COMPILER, NOW - HOUR);
    }
    let unreadable: PathBuf = profile.join(".fingerprint/gamma-00000000000000cc");
    fs::create_dir_all(&unreadable).expect("unreadable fingerprint directory");
    fs::write(unreadable.join("lib-gamma.timestamp"), "1").expect("a file the reader cannot use");
    let state: PathBuf = root.path().join("state");
    fs::create_dir_all(&state).expect("state");
    let first: UnitsPass = one_pass(&profile, &state);
    assert_eq!(first.read, 1, "{:?}", first.lines);
    let unchanged: usize = opens_in_profile(&profile, &state, "unchanged", "0");
    assert_eq!(
        unchanged, 0,
        "the unchanged profile with an unreadable fingerprint directory was opened"
    );
    add_old_unit(
        &profile,
        "delta",
        "00000000000000dd",
        NEW_COMPILER,
        NOW - HOUR,
    );
    let rebuilt: usize = opens_in_profile(&profile, &state, "rebuilt", "1");
    let one_read: usize = opens_in_profile(&profile, &state, "read_once", "read_once");
    let lock_probe_opens: usize = 2 * crate::lean_lock_probe::LOCK_FILE_NAMES.len();
    let one_pass_bound: usize = one_read + lock_probe_opens;
    assert!(rebuilt > 0, "the rebuilt profile was not read");
    assert!(
        rebuilt <= one_pass_bound,
        "the changed profile was opened {rebuilt} times, over the {one_pass_bound} opens of one read and the lock probe (one read opened {one_read})"
    );
}

#[test]
fn a_recent_unreadable_folder_is_read_again_until_it_is_quiet() {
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
    let unreadable: PathBuf = profile.join(".fingerprint/gamma-00000000000000cc");
    fs::create_dir_all(&unreadable).expect("unreadable fingerprint directory");
    fs::write(unreadable.join("lib-gamma.timestamp"), "1").expect("a file the reader cannot use");
    let state: PathBuf = root.path().join("state");
    fs::create_dir_all(&state).expect("state");
    state_the_times(&unreadable, the_same_three_times(NOW - 10));
    let first: UnitsPass = one_pass(&profile, &state);
    assert_eq!(first.read, 1, "{:?}", first.lines);
    let recent: UnitsPass = one_pass(&profile, &state);
    assert_eq!(
        recent.read, 1,
        "a refusal whose folder changed moments ago was trusted: {:?}",
        recent.lines
    );
    state_the_times(&unreadable, the_same_three_times(NOW - HOUR));
    let quiet: UnitsPass = one_pass(&profile, &state);
    assert_eq!(quiet.read, 1, "{:?}", quiet.lines);
    let skipped: UnitsPass = one_pass(&profile, &state);
    assert_eq!(
        skipped.read, 0,
        "a quiet refusal was read again: {:?}",
        skipped.lines
    );
}
