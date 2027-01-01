//! Controls for running automatic maintenance:
//!  the config read,
//! the Git invocations and their order,
//! the pre-2.47 retry,
//! and the failure paths.

use super::*;
/// Where the landing a run serves writes the step it is inside.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::ticker_beside_a_wait::with_a_ticker_beside;
use std::path::PathBuf;

/// Stand-in Git behavior for one test.
struct Stand {
    /// Exit status of the `config` invocation.
    config_exit: u8,
    /// Escaped `printf '%b'` text the `config` invocation prints.
    config_output: &'static str,
    /// Whether `--detach` fails as Git before 2.47 fails it.
    reject_detach: bool,
    /// Whether the `config` invocation ends itself with `SIGTERM`.
    signal_config: bool,
}

/// Write a stand-in Git that appends each invocation's arguments to a log and answers as `stand` says.
fn stand_in(
    root: &std::path::Path,
    stand: &Stand,
) -> (PathBuf, PathBuf) {
    let log: PathBuf = root.join("calls.log");
    let path: PathBuf = root.join("git");
    let signal_line: &str = if stand.signal_config {
        "kill -TERM $$\n"
    } else {
        ""
    };
    let reject_line: &str = if stand.reject_detach {
        "case \" $* \" in *\" --detach \"*) printf '%s\\n' \"error: unknown option 'detach'\" >&2; exit 129;; esac\n"
    } else {
        ""
    };
    let content: String = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\ncase \" $* \" in *\" config \"*) printf '%b' '{}'; printf 'fatal: bad config\\n' >&2; {}exit {};; esac\n{}exit 0\n",
        log.display(),
        stand.config_output,
        signal_line,
        stand.config_exit,
        reject_line,
    );
    executable(path.as_path(), content.as_bytes());
    return (path, log);
}

/// Read the logged invocations in order.
fn calls(log: &std::path::Path) -> Vec<String> {
    return std::fs::read_to_string(log)
        .unwrap_or_default()
        .lines()
        .map(String::from)
        .collect();
}

/// A context that starts the stand-in with the caller's global options and no overlay.
fn stand_context(
    path: PathBuf,
    global_prefix: &[&str],
) -> GitContext {
    return GitContext {
        real_git: path,
        overlay: Vec::new(),
        global_prefix: global_prefix
            .iter()
            .map(|option| return std::ffi::OsString::from(option))
            .collect(),
        common_dir: None,
        step_record: CurrentStepRecord::nothing(),
    };
}

/// Write a stand-in Git whose config read answers at once and whose maintenance sleeps 0.3 s.
/// What:
///  `slow_maintenance_context` makes a `GitContext` whose Git is a script that answers the config read with exit 1
///  and then sleeps before its maintenance run exits 0.
/// Why:
///  The sleep outlasts the ticker's 1 ms tick,
/// so a count of zero can only mean a wait that held its thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function slowMaintenanceContext(root: string): GitContext { executable(join(root, 'git'), '#!/bin/sh\n...sleep 0.3...'); return standContext(join(root, 'git'), []); }
/// ```
fn slow_maintenance_context(root: &std::path::Path) -> GitContext {
    let path: PathBuf = root.join("git");
    // The config read exits 1 so no key is set; the maintenance run sleeps before it exits 0.
    let script: String = String::from(
        "#!/bin/sh\ncase \" $* \" in *\" config \"*) printf 'fatal: none\\n' >&2; exit 1;; esac\nsleep 0.3\nexit 0\n",
    );
    executable(path.as_path(), script.as_bytes());
    return stand_context(path, &[]);
}

/// An unset configuration runs detached maintenance after the config read,
/// both with the caller's global options.
#[test]
fn unset_configuration_runs_detached_maintenance_with_the_global_prefix() {
    let root: PathBuf = fixture("maintenance-unset");
    let (path, log) = stand_in(
        root.as_path(),
        &Stand {
            config_exit: 1,
            config_output: "",
            reject_detach: false,
            signal_config: false,
        },
    );
    let outcome: AutoMaintenanceOutcome =
        run_auto_maintenance(&stand_context(path, &["-c", "x.y=z"]), root.as_path())
            .expect("maintenance ran");
    assert_eq!(outcome, AutoMaintenanceOutcome::Exited(0));
    let logged: Vec<String> = calls(log.as_path());
    assert_eq!(logged.len(), 2);
    assert!(logged[0].starts_with("-c x.y=z config --type=bool-or-int --null --get-regexp "));
    assert_eq!(logged[1], "-c x.y=z maintenance run --auto --detach");
    remove(root.as_path());
}

/// Git before 2.47 rejects `--detach` with 129,
/// and the step retries without it.
#[test]
fn rejected_detach_retries_without_the_flag() {
    let root: PathBuf = fixture("maintenance-retry");
    let (path, log) = stand_in(
        root.as_path(),
        &Stand {
            config_exit: 1,
            config_output: "",
            reject_detach: true,
            signal_config: false,
        },
    );
    let outcome: AutoMaintenanceOutcome =
        run_auto_maintenance(&stand_context(path, &[]), root.as_path()).expect("maintenance ran");
    assert_eq!(outcome, AutoMaintenanceOutcome::Exited(0));
    assert_eq!(
        calls(log.as_path())
            .into_iter()
            .skip(1)
            .collect::<Vec<String>>(),
        vec![
            String::from("maintenance run --auto --detach"),
            String::from("maintenance run --auto"),
        ]
    );
    remove(root.as_path());
}

/// A `maintenance.autodetach` of false runs the foreground form.
#[test]
fn detach_false_runs_the_foreground_form() {
    let root: PathBuf = fixture("maintenance-foreground");
    let (path, log) = stand_in(
        root.as_path(),
        &Stand {
            config_exit: 0,
            config_output: "maintenance.autodetach\\nfalse\\0",
            reject_detach: false,
            signal_config: false,
        },
    );
    let outcome: AutoMaintenanceOutcome =
        run_auto_maintenance(&stand_context(path, &[]), root.as_path()).expect("maintenance ran");
    assert_eq!(outcome, AutoMaintenanceOutcome::Exited(0));
    assert_eq!(
        calls(log.as_path()).last().map(String::as_str),
        Some("maintenance run --auto --no-detach")
    );
    remove(root.as_path());
}

/// A config read that fails with an exit status other than 0 or 1 skips maintenance and reports that status.
#[test]
fn failing_config_read_skips_maintenance_and_reports_its_status() {
    let root: PathBuf = fixture("maintenance-config-failure");
    let (path, log) = stand_in(
        root.as_path(),
        &Stand {
            config_exit: 128,
            config_output: "",
            reject_detach: false,
            signal_config: false,
        },
    );
    let outcome: AutoMaintenanceOutcome =
        run_auto_maintenance(&stand_context(path, &[]), root.as_path()).expect("config ran");
    assert_eq!(outcome, AutoMaintenanceOutcome::Exited(128));
    assert_eq!(calls(log.as_path()).len(), 1);
    remove(root.as_path());
}

/// A config read ended by a signal counts as exit 1,
/// so maintenance still runs,
/// as `exitCode ?? 1` does.
#[test]
fn signaled_config_read_counts_as_unset() {
    let root: PathBuf = fixture("maintenance-config-signal");
    let (path, log) = stand_in(
        root.as_path(),
        &Stand {
            config_exit: 0,
            config_output: "",
            reject_detach: false,
            signal_config: true,
        },
    );
    let outcome: AutoMaintenanceOutcome =
        run_auto_maintenance(&stand_context(path, &[]), root.as_path()).expect("maintenance ran");
    assert_eq!(outcome, AutoMaintenanceOutcome::Exited(0));
    assert_eq!(calls(log.as_path()).len(), 2);
    remove(root.as_path());
}

/// Config output that is not UTF-8 is an error and runs no maintenance.
#[test]
fn config_output_that_is_not_utf8_is_refused_before_maintenance() {
    let root: PathBuf = fixture("maintenance-config-utf8");
    let (path, log) = stand_in(
        root.as_path(),
        &Stand {
            config_exit: 0,
            config_output: "gc.auto\\n\\377\\0",
            reject_detach: false,
            signal_config: false,
        },
    );
    assert_eq!(
        run_auto_maintenance(&stand_context(path, &[]), root.as_path()),
        Err(MaintenanceError::ConfigNotUtf8)
    );
    assert_eq!(calls(log.as_path()).len(), 1);
    remove(root.as_path());
}

/// A disabled configuration runs no maintenance and reports the disabled outcome.
#[test]
fn disabled_configuration_runs_no_maintenance() {
    let root: PathBuf = fixture("maintenance-disabled");
    let (path, log) = stand_in(
        root.as_path(),
        &Stand {
            config_exit: 0,
            config_output: "maintenance.auto\\nfalse\\0",
            reject_detach: false,
            signal_config: false,
        },
    );
    let outcome: AutoMaintenanceOutcome =
        run_auto_maintenance(&stand_context(path, &[]), root.as_path()).expect("config ran");
    assert_eq!(outcome, AutoMaintenanceOutcome::Disabled);
    assert_eq!(calls(log.as_path()).len(), 1);
    remove(root.as_path());
}

/// Real Git:
/// a repository with `maintenance.auto` false reports the disabled outcome.
#[test]
fn real_repository_with_maintenance_disabled_reports_disabled() {
    let root: PathBuf = fixture("maintenance-real-disabled");
    let repo: PathBuf = repository(root.as_path(), "repo");
    git(repo.as_path(), &["config", "maintenance.auto", "false"]);
    assert_eq!(
        run_auto_maintenance(&git_context(), repo.as_path()).expect("config read"),
        AutoMaintenanceOutcome::Disabled
    );
    remove(root.as_path());
}

/// What:
///  The context of `git_context` with no global configuration at all,
///  in place of the fixtures' shared one.
///  `GitContext` is what one Git run is started with;
///  `.retain` keeps the variables its closure answers `true` for,
///  and `.push` adds one (`OsString` is the operating system's text,
///  the sibling of `String`).
/// Why:
///  Maintenance is what these controls are about,
///  and the shared file turns it off,
///  so it would decide every case before the repository's own settings were read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const context = { ...gitContext(), overlay: { ...gitContext().overlay, GIT_CONFIG_GLOBAL: '/nonexistent-global-config' } };
/// ```
fn a_context_whose_maintenance_the_repository_alone_decides() -> GitContext {
    let mut context: GitContext = git_context();
    context.overlay.retain(|(name, _)| {
        return name != "GIT_CONFIG_GLOBAL";
    });
    context.overlay.push((
        std::ffi::OsString::from("GIT_CONFIG_GLOBAL"),
        std::ffi::OsString::from("/nonexistent-global-config"),
    ));
    return context;
}

/// Real Git:
/// an empty repository runs `git maintenance run --auto` and exits 0.
#[test]
fn real_repository_runs_maintenance_and_exits_zero() {
    let root: PathBuf = fixture("maintenance-real-run");
    let repo: PathBuf = repository(root.as_path(), "repo");
    assert_eq!(
        run_auto_maintenance(
            &a_context_whose_maintenance_the_repository_alone_decides(),
            repo.as_path()
        )
        .expect("maintenance ran"),
        AutoMaintenanceOutcome::Exited(0)
    );
    remove(root.as_path());
}

/// Real Git:
/// a damaged configuration makes the config read fail with its own status,
/// and maintenance is skipped.
#[test]
fn real_damaged_configuration_skips_maintenance() {
    let root: PathBuf = fixture("maintenance-real-damaged");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join(".git").join("config"), b"[core\n\tbogus\n").expect("damage config");
    let outcome: AutoMaintenanceOutcome =
        run_auto_maintenance(&git_context(), repo.as_path()).expect("config read ran");
    assert!(matches!(outcome, AutoMaintenanceOutcome::Exited(code) if code != 0 && code != 1));
    remove(root.as_path());
}

/// A snapshot parsed from `(scope, record)` pairs,
/// read with or without global options.
fn listing_snapshot(
    records: &[(&str, &str)],
    without_global_options: bool,
) -> ConfigSnapshot {
    let mut bytes: Vec<u8> = Vec::new();
    for (scope, record) in records {
        bytes.extend_from_slice(scope.as_bytes());
        bytes.push(0);
        bytes.extend_from_slice(record.as_bytes());
        bytes.push(0);
    }
    return ConfigSnapshot::parse(bytes.as_slice(), without_global_options)
        .expect("a well-formed listing");
}

/// A snapshot that models the maintenance keys decides without any `config` start.
#[test]
fn a_snapshot_decides_without_starting_the_config_read() {
    let root: PathBuf = fixture("maintenance-snapshot-decides");
    let (path, log) = stand_in(
        root.as_path(),
        &Stand {
            config_exit: 0,
            config_output: "maintenance.auto\\nfalse\\0",
            reject_detach: false,
            signal_config: false,
        },
    );
    let foreground: ConfigSnapshot =
        listing_snapshot(&[("local", "maintenance.autodetach\nfalse")], true);
    let outcome: AutoMaintenanceOutcome = run_auto_maintenance_with(
        &stand_context(path.clone(), &[]),
        root.as_path(),
        Some(&foreground),
    )
    .expect("maintenance ran");
    assert_eq!(outcome, AutoMaintenanceOutcome::Exited(0));
    assert_eq!(
        calls(log.as_path()),
        vec![String::from("maintenance run --auto --no-detach")]
    );
    let disabled: ConfigSnapshot = listing_snapshot(&[("global", "gc.auto\n0")], true);
    assert_eq!(
        run_auto_maintenance_with(&stand_context(path, &[]), root.as_path(), Some(&disabled))
            .expect("decided"),
        AutoMaintenanceOutcome::Disabled
    );
    assert_eq!(
        calls(log.as_path()).len(),
        1,
        "a disabled decision started nothing more"
    );
    remove(root.as_path());
}

/// A snapshot with a value it does not model,
/// or one read with global options,
/// leaves the read to Git.
#[test]
fn a_snapshot_that_cannot_decide_starts_the_config_read() {
    let root: PathBuf = fixture("maintenance-snapshot-declines");
    let (path, log) = stand_in(
        root.as_path(),
        &Stand {
            config_exit: 1,
            config_output: "",
            reject_detach: false,
            signal_config: false,
        },
    );
    let suffixed: ConfigSnapshot = listing_snapshot(&[("local", "gc.auto\n1k")], true);
    run_auto_maintenance_with(
        &stand_context(path.clone(), &[]),
        root.as_path(),
        Some(&suffixed),
    )
    .expect("maintenance ran");
    assert_eq!(calls(log.as_path()).len(), 2);
    assert!(calls(log.as_path())[0].starts_with("config --type=bool-or-int "));
    std::fs::remove_file(log.as_path()).expect("reset the log");
    let optioned: ConfigSnapshot = listing_snapshot(&[("local", "gc.auto\n5")], false);
    run_auto_maintenance_with(&stand_context(path, &[]), root.as_path(), Some(&optioned))
        .expect("maintenance ran");
    assert!(calls(log.as_path())[0].starts_with("config --type=bool-or-int "));
    remove(root.as_path());
}

/// Real Git:
/// the decision from a real snapshot equals the decision from Git's own read,
/// for each spelling.
#[test]
fn real_snapshot_decisions_equal_the_decisions_from_the_config_read() {
    let root: PathBuf = fixture("maintenance-snapshot-real");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let context: GitContext = a_context_whose_maintenance_the_repository_alone_decides();
    for text in [
        "",
        "[maintenance]\n\tauto = false\n",
        "[maintenance]\n\tauto = off\n\tautodetach = no\n",
        "[gc]\n\tauto = 0\n",
        "[gc]\n\tauto = 6700\n\tautodetach = false\n",
        "[gc]\n\tauto = true\n",
        "[gc]\n\tauto\n",
        "[maintenance]\n\tauto = 1\n[gc]\n\tauto = 0\n",
        "[gc]\n\tauto = 1k\n",
        "[gc]\n\tauto = bogus\n",
    ] {
        std::fs::write(
            repo.join(".git/config"),
            format!("[core]\n\trepositoryformatversion = 0\n{text}"),
        )
        .expect("config");
        let snapshot: Option<ConfigSnapshot> =
            crate::running_the_real_git_program::reading_every_git_setting_once_and_looking_them_up::config_snapshot::read_config_snapshot(&context, repo.as_path());
        let from_git = read_maintenance_config(&context, repo.as_path());
        let from_snapshot: Option<BTreeMap<String, String>> = snapshot
            .as_ref()
            .and_then(ConfigSnapshot::maintenance_records);
        if let Some(records) = from_snapshot {
            let Ok(MaintenanceConfig::Records(expected)) = from_git else {
                panic!("{text}: the snapshot decided but Git's read did not produce records");
            };
            assert_eq!(
                auto_maintenance_arguments(&records),
                auto_maintenance_arguments(&expected),
                "{text}"
            );
            assert_eq!(records, expected, "{text}");
        }
    }
    remove(root.as_path());
}

/// What Git says while automatic maintenance runs is kept in the service's log,
/// in one entry that names the command.
#[test]
fn what_maintenance_says_is_kept_in_the_journal() {
    let root: PathBuf = fixture("maintenance-words");
    let path: PathBuf = root.join("git");
    let words: &str = "Auto packing the repository for optimum performance.";
    let script: String = format!(
        "#!/bin/sh\ncase \" $* \" in *\" maintenance \"*) printf '%s\\n' '{words}' >&2;; esac\nexit 0\n"
    );
    executable(path.as_path(), script.as_bytes());
    let entries = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
        let outcome = run_auto_maintenance(&stand_context(path.clone(), &[]), root.as_path())
            .expect("maintenance ran");
        assert_eq!(outcome, AutoMaintenanceOutcome::Exited(0));
    });
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert!(
        entries[0]
            .message
            .contains(format!("git maintenance run --auto --detach said: {words}").as_str()),
        "{:?}",
        entries[0]
    );
    remove(root.as_path());
}

/// What:
///  The wait for maintenance is the runtime's:
/// a task beside it runs while Git works.
/// Why:
///   The landing round runs as tasks of the runtime,
/// and a wait that held its thread would stop the round's other directories;
/// the count is zero for a wait that slept the thread
/// (`package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/ticker_beside_a_wait.rs`).
#[cfg(unix)]
#[test]
fn the_wait_for_maintenance_lets_other_tasks_run() {
    let root: PathBuf = fixture("maintenance-awaiting-wait");
    let context: GitContext = slow_maintenance_context(root.as_path());
    let (outcome, ticks): (Result<AutoMaintenanceOutcome, MaintenanceError>, u32) =
        with_a_ticker_beside(run_auto_maintenance_with_awaiting(
            &context,
            root.as_path(),
            None,
        ));
    assert_eq!(
        outcome.expect("maintenance ran"),
        AutoMaintenanceOutcome::Exited(0)
    );
    assert!(
        ticks > 0,
        "the wait for maintenance held the thread: the task beside it never ran"
    );
    remove(root.as_path());
}

/// What:
///  The awaited face of a stand-in Git whose maintenance sleeps answers what the synchronous face answers.
/// Why:
///   The two faces read one configuration and run one command line;
/// a difference between them would be a landing whose upkeep differs from a command's.
/// The stand-in's maintenance sleeps after its config read,
///  so the awaited future outlasts a tick before it answers,
/// and a count of zero can only mean a wait that held the thread.
#[test]
fn the_awaited_face_answers_what_the_synchronous_face_answers() {
    let root: PathBuf = fixture("maintenance-awaiting-same-answer");
    let context: GitContext = slow_maintenance_context(root.as_path());
    let answered: AutoMaintenanceOutcome =
        run_auto_maintenance(&context, root.as_path()).expect("maintenance ran");
    let (awaited_result, ticks): (Result<AutoMaintenanceOutcome, MaintenanceError>, u32) =
        with_a_ticker_beside(run_auto_maintenance_with_awaiting(
            &context,
            root.as_path(),
            None,
        ));
    let awaited: AutoMaintenanceOutcome = awaited_result.expect("maintenance ran");
    assert_eq!(awaited, answered);
    assert_eq!(
        answered,
        AutoMaintenanceOutcome::Exited(0),
        "the stand-in's maintenance ran"
    );
    assert!(
        ticks > 0,
        "the wait for maintenance held the thread: the task beside it never ran"
    );
    remove(root.as_path());
}
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
