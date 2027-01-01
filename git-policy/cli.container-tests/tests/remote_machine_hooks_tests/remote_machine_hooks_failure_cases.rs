//! Rust-only failure controls for the production rented machine hooks.

use crate::support::remote_machine_hooks_fixture_runner::{
    FixtureRule,
    FixtureRunner,
};
use crate::support::remote_machine_hooks_fixture_tree::{
    fixture_document,
    input_text,
    path_text,
    repository_root,
    scratch_case,
    write_fixture_lock,
};
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackend,
    guest_backend_of,
    kind_of,
};
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::remote_machine_error::RemoteMachineFailure;
use git_policy_cli_container_tests::remote_machine_hooks_production::ProductionRemoteMachineHooks;
use git_policy_cli_container_tests::remote_machine_main::RemoteMachineHooks;
use serde_json::Value;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

fn libvirt() -> GuestBackend {
    return guest_backend_of(kind_of("libvirt").expect("libvirt backend"));
}

fn ovh() -> GuestBackend {
    return guest_backend_of(kind_of("ovh").expect("ovh backend"));
}

fn rule(
    program: Option<&str>,
    parts: &[&str],
    status: i32,
    stdout: &str,
    stderr: &str,
) -> FixtureRule {
    return FixtureRule {
        program: program.map(str::to_owned),
        match_parts: parts
            .iter()
            .map(|part| return String::from(*part))
            .collect(),
        status,
        stdout: String::from(stdout),
        stderr: String::from(stderr),
        timed_out: false,
        problem: None,
    };
}

struct Case {
    _scratch: tempfile::TempDir,
    case_dir: String,
    log_dir: PathBuf,
    chosen: GuestFacts,
}

fn case(prefix: &str) -> Case {
    let scratch = scratch_case(prefix);
    let log_dir: PathBuf = scratch.path().join("logs");
    fs::create_dir_all(log_dir.as_path()).expect("log folder");
    let case_dir: String = path_text(scratch.path());
    let log_dir_text: String = path_text(log_dir.as_path());
    return Case {
        _scratch: scratch,
        case_dir,
        log_dir,
        chosen: GuestFacts {
            name: String::from("zh-r1"),
            log_dir: log_dir_text,
        },
    };
}

fn lock_text() -> String {
    let document: Value = fixture_document();
    return String::from(input_text(&document, "lockText"));
}

fn prepare(
    hooks: &mut ProductionRemoteMachineHooks,
    runner: &mut FixtureRunner,
    case: &Case,
    lock_path: &str,
) -> Result<(), RemoteMachineFailure> {
    let mut write = |_text: &str| {};
    return hooks.prepare(
        runner,
        &case.chosen,
        &libvirt(),
        "9f2c1d0e5b7a4c3f8d6e1a2b3c4d5e6f",
        Some(lock_path),
        &mut write,
    );
}

#[test]
fn prepare_refuses_a_missing_lock_file_before_any_program_runs() {
    let case = case("missing-lock");
    let missing: PathBuf = Path::new(case.case_dir.as_str()).join("absent.json");
    let missing_text: String = path_text(missing.as_path());
    let mut runner = FixtureRunner::from_rules(Vec::new());
    let mut hooks = ProductionRemoteMachineHooks::new();
    let failure = prepare(&mut hooks, &mut runner, &case, missing_text.as_str())
        .expect_err("missing lock refuses");
    assert_eq!(failure.name(), "Error");
    assert_eq!(
        failure.message(),
        format!("ENOENT: no such file or directory, open '{missing_text}'")
    );
    assert!(runner.calls.is_empty());
    assert!(
        fs::read_dir(case.log_dir.as_path())
            .expect("logs")
            .next()
            .is_none()
    );
}

#[test]
fn prepare_refuses_malformed_lock_json_before_any_program_runs() {
    let case = case("bad-lock");
    let lock_path: String = write_fixture_lock(Path::new(case.case_dir.as_str()), "{");
    let mut runner = FixtureRunner::from_rules(Vec::new());
    let mut hooks = ProductionRemoteMachineHooks::new();
    let failure = prepare(&mut hooks, &mut runner, &case, lock_path.as_str())
        .expect_err("malformed lock refuses");
    assert_eq!(failure.name(), "RentedMachineError");
    assert_eq!(
        failure.message(),
        format!(
            "{lock_path} is not JSON (Expected property name or '}}' in JSON at position 1 (line 1 column 2)), so the releases a rented machine installs cannot be read"
        )
    );
    assert!(runner.calls.is_empty());
}

#[test]
fn prepare_reports_a_timed_out_launcher_without_tailing_the_log() {
    let case = case("prepare-timeout");
    let lock_path: String =
        write_fixture_lock(Path::new(case.case_dir.as_str()), lock_text().as_str());
    let mut timed_out: FixtureRule = rule(Some("mvm"), &["exec", ".launch.sh"], -1, "", "");
    timed_out.timed_out = true;
    let rules = vec![rule(Some("mvm"), &["push"], 0, "", ""), timed_out];
    let mut runner = FixtureRunner::from_rules(rules);
    let mut hooks = ProductionRemoteMachineHooks::new();
    let failure = prepare(&mut hooks, &mut runner, &case, lock_path.as_str())
        .expect_err("timed out launcher refuses");
    assert_eq!(failure.name(), "GuestDriverError");
    assert!(
        failure
            .message()
            .contains("was still running after 120000 ms")
    );
    assert_eq!(runner.calls.len(), 3);
    assert!(runner.calls.iter().all(|call| {
        return !call.args.join(" ").contains("tail --lines");
    }));
}

#[test]
fn prepare_reports_a_missing_program_as_a_start_problem() {
    let case = case("prepare-missing-program");
    let lock_path: String =
        write_fixture_lock(Path::new(case.case_dir.as_str()), lock_text().as_str());
    let mut missing: FixtureRule = rule(Some("mvm"), &["push", ".step.sh"], -1, "", "");
    missing.problem = Some(String::from("spawn mvm ENOENT"));
    let mut runner = FixtureRunner::from_rules(vec![missing]);
    let mut hooks = ProductionRemoteMachineHooks::new();
    let failure = prepare(&mut hooks, &mut runner, &case, lock_path.as_str())
        .expect_err("missing program refuses");
    assert_eq!(failure.name(), "GuestDriverError");
    assert!(
        failure
            .message()
            .contains("could not be run: spawn mvm ENOENT")
    );
    assert_eq!(runner.calls.len(), 1);
}

#[test]
fn snapshot_reports_a_timed_out_tar_without_pushing() {
    let case = case("snapshot-tar-timeout");
    let repo_root_text: String = path_text(repository_root().as_path());
    let mut timed_out: FixtureRule = rule(Some("tar"), &[], -1, "", "");
    timed_out.timed_out = true;
    let mut runner = FixtureRunner::from_rules(vec![timed_out]);
    let mut hooks = ProductionRemoteMachineHooks::new();
    let failure = hooks
        .push_worktree_snapshot(
            &mut runner,
            &case.chosen,
            &libvirt(),
            repo_root_text.as_str(),
        )
        .expect_err("timed out tar refuses");
    assert_eq!(failure.name(), "GuestDriverError");
    assert!(
        failure
            .message()
            .contains("was still running after 120000 ms")
    );
    assert_eq!(runner.calls.len(), 1);
    assert_eq!(runner.calls[0].program, "tar");
}

#[test]
fn snapshot_reports_a_missing_tar_program_as_a_start_problem() {
    let case = case("snapshot-missing-tar");
    let repo_root_text: String = path_text(repository_root().as_path());
    let mut missing: FixtureRule = rule(Some("tar"), &[], -1, "", "");
    missing.problem = Some(String::from("spawn tar ENOENT"));
    let mut runner = FixtureRunner::from_rules(vec![missing]);
    let mut hooks = ProductionRemoteMachineHooks::new();
    let failure = hooks
        .push_worktree_snapshot(
            &mut runner,
            &case.chosen,
            &libvirt(),
            repo_root_text.as_str(),
        )
        .expect_err("missing tar refuses");
    assert_eq!(failure.name(), "GuestDriverError");
    assert!(
        failure
            .message()
            .contains("could not be run: spawn tar ENOENT")
    );
    assert_eq!(runner.calls.len(), 1);
}

#[test]
fn snapshot_reports_a_timed_out_shared_folder_command() {
    let case = case("snapshot-shared-timeout");
    let repo_root_text: String = path_text(repository_root().as_path());
    let mut timed_out: FixtureRule = rule(Some("mvm"), &["install", "--directory"], -1, "", "");
    timed_out.timed_out = true;
    let rules = vec![rule(Some("tar"), &[], 0, "", ""), timed_out];
    let mut runner = FixtureRunner::from_rules(rules);
    let mut hooks = ProductionRemoteMachineHooks::new();
    let failure = hooks
        .push_worktree_snapshot(&mut runner, &case.chosen, &ovh(), repo_root_text.as_str())
        .expect_err("timed out shared folder refuses");
    assert_eq!(failure.name(), "GuestDriverError");
    assert!(
        failure
            .message()
            .contains("was still running after 120000 ms")
    );
    assert_eq!(runner.calls.len(), 2);
    assert_eq!(runner.calls[0].program, "tar");
    assert!(
        runner.calls[1]
            .args
            .join(" ")
            .contains("install --directory")
    );
}

#[test]
fn snapshot_prepares_the_shared_folder_once_for_two_pushes() {
    let case = case("snapshot-shared-once");
    let repo_root_text: String = path_text(repository_root().as_path());
    let rules = vec![
        rule(Some("tar"), &[], 0, "", ""),
        rule(Some("mvm"), &["install", "--directory"], 0, "", ""),
        rule(Some("mvm"), &["push"], 0, "", ""),
    ];
    let mut runner = FixtureRunner::from_rules(rules);
    let mut hooks = ProductionRemoteMachineHooks::new();
    hooks
        .push_worktree_snapshot(&mut runner, &case.chosen, &ovh(), repo_root_text.as_str())
        .expect("first push succeeds");
    hooks
        .push_worktree_snapshot(&mut runner, &case.chosen, &ovh(), repo_root_text.as_str())
        .expect("second push succeeds");
    let installs: usize = runner
        .calls
        .iter()
        .filter(|call| return call.args.join(" ").contains("install --directory"))
        .count();
    assert_eq!(installs, 1);
    assert_eq!(runner.calls.len(), 5);
}
