//! What:
//!  The control that a build shaped like the release,
//!  made without the `test-only-switches` feature,
//!  reads none of the crate's test-only variables:
//!  every value a control would arm is set,
//!  and every switch's reader still answers what a released run answers.
//! Why:
//!  A unit's `Environment=` line can set a test-only variable,
//!  and one that arms a fault can kill or stall the commit service,
//!  so the release must hold no read of them at all
//!  (`doc/decision/cli-git-test-only-switches-compiled-out-of-release.md`).
//!  A build with the feature on cannot show that,
//!  because it reads every one of them by design,
//!  so this control is compiled only where the feature is off and does its work in a child of the test binary,
//!  as `the_parts_that_run_as_root_and_the_scans_they_make/the_root_start_probe/probe_deadline_tests.rs` asks its own question of a build without its feature.
//!  A plant that removes a gating `cfg` makes the child's answer differ here,
//!  naming the switch that was read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! spawnSync(binary, ['--exact', name], { env: { ...everySwitchSet } }); // the child asserts each shipped answer
//! ```
#![cfg(not(feature = "test-only-switches"))]

use crate::making_and_mounting_a_worktree_clone::the_account_companion_of_the_zfs_add::companion_test_switch::{
    Switch,
    TEST_SWITCH_VARIABLE as COMPANION_SWITCH_VARIABLE,
    from_environment as the_companion_switch_from_environment,
};
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::runtime_probe::is_requested;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::session_runtime_directory_and_bus_address::{
    BUS_ADDRESS_SWITCH,
    RUNTIME_DIRECTORY_SWITCH,
    STANDARD_RUNTIME_DIRECTORY_SWITCH,
    bus_address,
    runtime_directory,
    standard_runtime_folder,
};
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::the_build_of_the_process_runtime::the_pause_a_control_asks_for;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_one_git_command_does::RUNTIME_BUILD_PAUSE_VARIABLE;
use crate::running_every_check_in_order::the_built_in_policies::policy_real_home::{
    ACCOUNT_HOME_SWITCH,
    account_home_of,
};
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin_home_and_cache::passwd_home_of;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_one_git_command_does::RUNTIME_PROBE_VARIABLE;
use crate::running_the_real_git_program::clearing_leftover_reference_locks::lock_birth_times::{
    BIRTH_TIME_VARIABLE,
    BirthTimes,
    times_in_force,
};
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::how_long_a_push_may_show_nothing::{
    CONNECTED_WINDOW_VARIABLE,
    connected_window,
};
use crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_sink::TEST_SOCKET_VARIABLE;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::{
    FAULT_VARIABLE,
    FIRST_BATCH_VARIABLE,
    QUEUED_DIRECTORY_VARIABLE,
    pinned_first_batch,
    queued,
    reach,
};
use crate::names_kept_from_the_earlier_release::talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left::service_warm_request_control_window::{
    PARK_VARIABLE,
    the_answer_waits_where_a_control_says,
};
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::CONNECTED_PUSH_QUIET_WINDOW;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_start_probe::TestSwitch;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_start_probe::probe_test_switch::{
    KEEP_DESCRIPTOR_VARIABLE,
    TEST_SWITCH_VARIABLE as PROBE_SWITCH_VARIABLE,
    keep_descriptor_from_environment,
    test_switch_from_environment,
};
use crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::{
    PHASE_SIGNAL_VARIABLE,
    Phase,
    reach_transaction_phase,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_plan::{
    HOLD_CONSUME_VARIABLE,
    HOLD_STEP_VARIABLE,
    HOLD_UNTIL_VARIABLE,
    Stops,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_stop_after_variable::STOP_AFTER_VARIABLE;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

/// The variable that tells the child it is the child.
/// Why:
///  The control runs the same test name in a child,
///  and the child must do the child's one body rather than start another child.
const THE_CHILD: &str = "CLI_GIT_TEST_ONLY_SWITCH_CHILD";

/// This control's own test path,
/// which the child is started on.
const THE_TEST: &str = "waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::no_switch_is_read_without_its_feature_tests::a_build_without_the_feature_reads_no_test_only_switch";

/// The fault point the fault-point switch names,
/// which a build with the feature ends the process at.
const A_FAULT_POINT: &str = "after-intent";

/// The phase and the action the phase-marker switch names,
/// which a build with the feature ends the process at.
const A_KILLED_PHASE: &str = "merge-intent:kill";

/// The name of the parking point inside the folder this control's parent gives it,
/// where a build with the feature leaves its `.answered` file.
const THE_PARK_NAME: &str = "park";

/// What:
///  The file a parking control leaves beside the point it named.
/// Why:
///  The control reads the same sibling name the park itself writes,
///  so a build that read the switch and wrote one is caught by a file that exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answeredBeside(park: Path): Path { return park.withName(`${park.name}.answered`) }
/// ```
fn answered_beside(point: &Path) -> PathBuf {
    // `with_extension` replaces what follows the last dot of the name, and the point has none, so the name gains the
    // suffix the park writes.
    return point.with_extension("answered");
}

/// What:
///  The parking point this control's parent gave the child,
///  read from the environment as the control's own bookkeeping rather than as the code under test reads it.
/// Why:
///  The child's fixture folders are its own,
///  and this is how a path the parent made reaches the child that must check it;
///  the value the *crate* would read is the same variable,
/// which the assertions below show it never does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theParkGiven(parkFolder: Path): Path { return join(parkFolder, 'park') }
/// ```
fn the_park_a_control_names(folder: &Path) -> PathBuf {
    return folder.join(THE_PARK_NAME);
}

/// Says which switch is about to be asked,
/// so a child that a switch ends names it in its output.
fn asking(variable: &str) {
    eprintln!("a build without the feature asks {variable} and expects no answer");
}

/// What:
///  Asks every switch's reader while the value a control arms is set,
///  and asserts the answer a released run gives.
/// Why:
///  A read that survived in the release answers the armed value here,
///  which no assertion below accepts,
///  so the control fails naming the switch rather than passing quietly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(reach('after-intent')).toBeUndefined(); // this process is still alive
/// ```
fn the_answers_a_build_without_the_feature_gives() {
    asking(FAULT_VARIABLE);
    // The fault point would end this process; reaching the next line is the answer.
    reach(A_FAULT_POINT);

    asking(QUEUED_DIRECTORY_VARIABLE);
    // The queue directory the parent made for this run, read as the control's own name for it.
    let queue: PathBuf = PathBuf::from(
        std::env::var_os(QUEUED_DIRECTORY_VARIABLE).expect("the queue directory this control set"),
    );
    queued("request-1");
    let left: usize = std::fs::read_dir(queue.as_path())
        .expect("the queue directory")
        .count();
    assert_eq!(
        left, 0,
        "a release build wrote {left} queued-request files for {QUEUED_DIRECTORY_VARIABLE}"
    );

    asking(FIRST_BATCH_VARIABLE);
    assert_eq!(
        pinned_first_batch(),
        None,
        "a release build read {FIRST_BATCH_VARIABLE}"
    );

    asking(TEST_SOCKET_VARIABLE);
    // The address an entry goes to: a released run reaches nothing here, because a unit-test build that was given no
    // switch names no socket at all, and a build that read the switch would name the one this run was given.
    assert_eq!(
        crate::waits_logs_names_and_checksums_used_everywhere::keeping_a_line_the_wrapper_printed_in_the_journal::client_journal::target(),
        None,
        "a release build read {TEST_SOCKET_VARIABLE}"
    );

    asking(PARK_VARIABLE);
    let park: PathBuf = the_park_a_control_names(Path::new(
        &std::env::var_os(PARK_VARIABLE).expect("the park folder this control set"),
    ));
    let found: bool = the_answer_waits_where_a_control_says(true);
    assert!(found, "a released run answers the look's own answer, true");
    assert!(
        !answered_beside(park.as_path()).exists(),
        "a release build read {PARK_VARIABLE} and wrote its answered file"
    );

    asking(STOP_AFTER_VARIABLE);
    // No switch at all, which is what every add of a released run reads.
    assert_eq!(
        Stops::from_environment(),
        Ok(Stops::none()),
        "a release build read an add switch"
    );

    asking(RUNTIME_PROBE_VARIABLE);
    // The environment a command was started with, holding the variable a control sets.
    let probe_environment: Vec<(OsString, OsString)> =
        vec![(OsString::from(RUNTIME_PROBE_VARIABLE), OsString::from("1"))];
    assert!(
        !is_requested(crate::waits_logs_names_and_checksums_used_everywhere::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches::value_in(
            probe_environment.as_slice(),
            RUNTIME_PROBE_VARIABLE
        )),
        "a release build read {RUNTIME_PROBE_VARIABLE}"
    );

    asking(PROBE_SWITCH_VARIABLE);
    assert_eq!(
        test_switch_from_environment(),
        TestSwitch::None,
        "a release build read {PROBE_SWITCH_VARIABLE}"
    );

    asking(KEEP_DESCRIPTOR_VARIABLE);
    assert!(
        !keep_descriptor_from_environment(),
        "a release build read {KEEP_DESCRIPTOR_VARIABLE}"
    );

    asking(CONNECTED_WINDOW_VARIABLE);
    let window_environment: Vec<(OsString, OsString)> = vec![(
        OsString::from(CONNECTED_WINDOW_VARIABLE),
        OsString::from("1"),
    )];
    assert_eq!(
        connected_window(window_environment.as_slice()),
        CONNECTED_PUSH_QUIET_WINDOW,
        "a release build read {CONNECTED_WINDOW_VARIABLE}"
    );

    asking(RUNTIME_BUILD_PAUSE_VARIABLE);
    assert_eq!(
        the_pause_a_control_asks_for(),
        Duration::ZERO,
        "a release build read {RUNTIME_BUILD_PAUSE_VARIABLE}"
    );

    asking(PHASE_SIGNAL_VARIABLE);
    // The marker would end this process; returning at all is the answer.
    let reached: Result<(), crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::PhaseMarkerError> =
        reach_transaction_phase(Phase::MergeIntent, None);
    assert!(
        reached.is_ok(),
        "a release build read {PHASE_SIGNAL_VARIABLE}: {reached:?}"
    );

    asking(BIRTH_TIME_VARIABLE);
    assert_eq!(
        times_in_force(),
        BirthTimes::Recorded,
        "a release build read {BIRTH_TIME_VARIABLE}"
    );

    asking(COMPANION_SWITCH_VARIABLE);
    assert_eq!(
        the_companion_switch_from_environment(),
        Switch::None,
        "a release build read {COMPANION_SWITCH_VARIABLE}"
    );

    asking(RUNTIME_DIRECTORY_SWITCH);
    assert_eq!(
        runtime_directory(),
        None,
        "a release build read {RUNTIME_DIRECTORY_SWITCH}"
    );

    asking(STANDARD_RUNTIME_DIRECTORY_SWITCH);
    assert_eq!(
        standard_runtime_folder(),
        None,
        "a release build read {STANDARD_RUNTIME_DIRECTORY_SWITCH}"
    );

    asking(ACCOUNT_HOME_SWITCH);
    let home_environment: Vec<(OsString, OsString)> = vec![(
        OsString::from(ACCOUNT_HOME_SWITCH),
        OsString::from("@the-account-home-this-run-names"),
    )];
    assert_eq!(
        account_home_of(home_environment.as_slice()),
        passwd_home_of(rustix::process::geteuid().as_raw()).ok(),
        "a release build read {ACCOUNT_HOME_SWITCH}"
    );

    asking(BUS_ADDRESS_SWITCH);
    assert_eq!(
        bus_address(),
        None,
        "a release build read {BUS_ADDRESS_SWITCH}"
    );
}

/// What:
///  Every test-only variable a control arms,
///  with the value a control gives it,
///  and the two folders this run made for the switches that name a path.
/// Why:
///  One list is what the child is started with,
///  so a variable this list lacks is a variable this control does not show a release ignoring;
///  each value is one a build with the feature acts on,
/// never one it could not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const armed: [string, string][] = [[FAULT_VARIABLE, 'after-intent'], /* … */];
/// ```
fn every_switch_a_control_arms(
    queue: &Path,
    park_folder: &Path,
) -> Vec<(&'static str, OsString)> {
    // One pair per test-only variable, as the name and the value the child's environment carries.
    let pairs: Vec<(&str, OsString)> = vec![
        (THE_CHILD, OsString::from("1")),
        (FAULT_VARIABLE, OsString::from(A_FAULT_POINT)),
        (QUEUED_DIRECTORY_VARIABLE, queue.as_os_str().to_os_string()),
        (FIRST_BATCH_VARIABLE, OsString::from("7")),
        (
            TEST_SOCKET_VARIABLE,
            OsString::from("@the-socket-this-run-names"),
        ),
        (PARK_VARIABLE, park_folder.as_os_str().to_os_string()),
        (STOP_AFTER_VARIABLE, OsString::from("claim")),
        (HOLD_STEP_VARIABLE, OsString::from("slot")),
        (
            HOLD_UNTIL_VARIABLE,
            OsString::from("the-file-this-run-waits-for"),
        ),
        (HOLD_CONSUME_VARIABLE, OsString::from("1")),
        (RUNTIME_PROBE_VARIABLE, OsString::from("1")),
        (PROBE_SWITCH_VARIABLE, OsString::from("disabled")),
        (KEEP_DESCRIPTOR_VARIABLE, OsString::from("1")),
        (CONNECTED_WINDOW_VARIABLE, OsString::from("1")),
        (RUNTIME_BUILD_PAUSE_VARIABLE, OsString::from("60000")),
        (PHASE_SIGNAL_VARIABLE, OsString::from(A_KILLED_PHASE)),
        (BIRTH_TIME_VARIABLE, OsString::from("none")),
        (COMPANION_SWITCH_VARIABLE, OsString::from("disabled")),
        (
            RUNTIME_DIRECTORY_SWITCH,
            OsString::from("@the-runtime-directory-this-run-names"),
        ),
        (
            STANDARD_RUNTIME_DIRECTORY_SWITCH,
            OsString::from("@the-standard-runtime-directory-this-run-names"),
        ),
        (
            BUS_ADDRESS_SWITCH,
            OsString::from("unix:path=/the-bus-this-run-names"),
        ),
        (
            ACCOUNT_HOME_SWITCH,
            OsString::from("@the-account-home-this-run-names"),
        ),
    ];
    let mut environment: Vec<(&'static str, OsString)> = Vec::new();
    for (variable, value) in pairs {
        // The pair the child's environment carries: the constant's own name and the owned value beside it.
        environment.push((variable, value));
    }
    return environment;
}

/// A build made without the feature reads no test-only switch,
/// whatever the environment holds.
#[test]
fn a_build_without_the_feature_reads_no_test_only_switch() {
    if std::env::var_os(THE_CHILD).is_some() {
        the_answers_a_build_without_the_feature_gives();
        return;
    }
    // Two folders this run owns: the queue a control would watch, and the folder the parking point sits in. A build that
    // read either switch writes into them, which the child then finds.
    let queue: PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("release-ignores-switches-queue");
    let park_folder: PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("release-ignores-switches-park");
    // The release file a parking control would wait for, left at once so a build that parked its answer here returns
    // rather than holding the control open.
    let release: PathBuf =
        answered_beside(the_park_a_control_names(park_folder.as_path()).as_path())
            .with_extension("release");
    std::fs::write(release.as_path(), b"").expect("the control's release file");
    let owned: Vec<(&'static str, OsString)> =
        every_switch_a_control_arms(queue.as_path(), park_folder.as_path());
    // The pairs as `ChildTest` takes them: each name is the constant's own text, and each value is lent from `owned`.
    let mut environment: Vec<(&str, &std::ffi::OsStr)> = Vec::new();
    for (name, value) in owned.iter() {
        environment.push((*name, value.as_os_str()));
    }
    // The child runs this same test name and gets every switch armed; `passed` fails this control, with both of the child's
    // streams, when the child did not end cleanly or ran no single passing test.
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::passed(monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest {
        exact_test: THE_TEST,
        environment: environment.as_slice(),
        ..monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest::default()
    });
}
