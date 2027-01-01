//! What:
//!  Captured-fixture controls for the concurrent process runner.
//! Why:
//!  Every captured TypeScript case,
//!  including failed starts,
//!  signals,
//!  input,
//!  binary bytes,
//!  held descendant pipes and group cleanup,
//!  runs against real child processes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // process-fixture.unit.test.ts plus runner_cases.json rows
//! ```

use monochromatic_empty_home as _;

/// Import the runner fixture helpers.
/// What:
///     `concurrent_process_runner_support` builds specs and compares normalized results.
/// Why:
///     The runner test uses one fixture reading and normalization path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as support from './concurrent_process_runner_support/mod.rs';
/// ```
mod concurrent_process_runner_support;

/// Import the public runner boundary under test.
/// What:
///     `kill_active_groups`,
/// `run_bytes`,
/// `run_checked`,
/// `run_process`,
/// `start_process` and the types.
/// Why:
///     The tests exercise the exact API the scenario modules will call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { killActiveGroups, runBytes, runChecked, runProcess, startProcess } from './process-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_process::{
    CommandSpec,
    kill_active_groups,
    run_bytes,
    run_checked,
    run_process,
    start_process,
};

/// Import the shared outcome record for helper function parameters.
/// What:
///     `ProcessOutcome` is the settled result compared with the fixture.
/// Why:
///     The result helper takes the shared record type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProcessOutcome } from './process-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_process::ProcessOutcome;

/// Import the support helpers that read fixtures and normalize fields.
/// What:
///     The support module is named explicitly at each call for a reader following the test.
/// Why:
///     Fixture materialization and comparison stay in one tested place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assert_error, assert_outcome, fresh_root, helper_binary } from './concurrent_process_runner_support/mod.rs';
/// ```
use self::concurrent_process_runner_support::{
    assert_error,
    assert_outcome,
    byte_list,
    fresh_root,
    helper_binary,
    lock_runner,
    runner_fixture,
    spec_from_input,
    wait_for_path,
};
use serde_json::Value;
use std::path::Path;
use std::time::Duration;

/// What:
///  Run one captured runner case and assert its expected value.
/// Why:
///  The dispatch keeps each captured case kind explicit and typed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// switch (case.kind) { case 'run-process': ...; }
/// ```
async fn run_captured_case(
    case: &Value,
    root: &Path,
    program: &Path,
) -> Result<(), String> {
    let case_name: &str = case["name"].as_str().expect("the case name is a string");
    let kind: &str = case["kind"].as_str().expect("the case kind is a string");
    let input: &Value = &case["input"];
    let expected: &Value = &case["expected"];
    match kind {
        "start-failure" => {
            let spec: CommandSpec = spec_from_input(input, root, program);
            let first: Result<git_policy_cli_e2e::concurrent_process::RunningProcess, String> =
                start_process(spec);
            let error: String = match first {
                Ok(_unexpected) => panic!("case {case_name} must reject a missing command"),
                Err(message) => message,
            };
            assert_error(error.as_str(), &expected["error"], root, program, case_name);
            let second_spec: CommandSpec = spec_from_input(input, root, program);
            let second: Result<git_policy_cli_e2e::concurrent_process::RunningProcess, String> =
                start_process(second_spec);
            assert!(
                second.is_err(),
                "case {case_name} rejects the missing command twice and keeps the process alive"
            );
        }
        "run-process" => {
            let spec: CommandSpec = spec_from_input(input, root, program);
            let outcome: ProcessOutcome = run_process(spec).await.expect("the process runs");
            assert_outcome(&outcome, &expected["outcome"], root, program, case_name);
        }
        "run-bytes-success" => {
            let spec: CommandSpec = spec_from_input(input, root, program);
            let bytes: Vec<u8> = run_bytes(spec).await.expect("the bytes command succeeds");
            let expected_bytes: Vec<u8> = byte_list(&expected["stdoutBytes"]);
            assert_eq!(bytes, expected_bytes, "case {case_name} stdout bytes");
        }
        "run-bytes-error" => {
            let spec: CommandSpec = spec_from_input(input, root, program);
            let error: String = match run_bytes(spec).await {
                Ok(_unexpected) => {
                    panic!("case {case_name} must reject a nonzero or signalled command")
                }
                Err(message) => message,
            };
            assert_error(error.as_str(), &expected["error"], root, program, case_name);
        }
        "run-checked-success" => {
            let spec: CommandSpec = spec_from_input(input, root, program);
            let stdout: String = run_checked(spec)
                .await
                .expect("the checked command succeeds");
            let expected_stdout: &str = expected["stdout"]
                .as_str()
                .expect("the captured stdout is a string");
            assert_eq!(stdout, expected_stdout, "case {case_name} stdout");
        }
        "run-checked-error" => {
            let spec: CommandSpec = spec_from_input(input, root, program);
            let error: String = match run_checked(spec).await {
                Ok(_unexpected) => panic!("case {case_name} must reject a failing command"),
                Err(message) => message,
            };
            assert_error(error.as_str(), &expected["error"], root, program, case_name);
        }
        "kill-settled-group" => {
            let ok_spec: CommandSpec = spec_from_input(input, root, program);
            let emit_spec: CommandSpec = CommandSpec {
                args: vec![String::from("emit")],
                ..ok_spec.clone()
            };
            let before: ProcessOutcome = run_process(emit_spec).await.expect("emit settles");
            assert_outcome(&before, &expected["before"], root, program, case_name);
            let running = start_process(ok_spec).expect("the ok process starts");
            let settled: ProcessOutcome = running.outcome().await;
            assert_outcome(&settled, &expected["settled"], root, program, case_name);
            running
                .kill_group()
                .expect("killing a settled group ignores ESRCH");
            assert!(
                expected["killError"].is_null(),
                "case {case_name} expected no kill error"
            );
            assert_eq!(
                running.is_settled(),
                expected["isSettled"]
                    .as_bool()
                    .expect("expected isSettled is a boolean"),
                "case {case_name} settled flag"
            );
        }
        "held-descendant-pipe" => {
            let spec: CommandSpec = spec_from_input(input, root, program);
            let running = start_process(spec).expect("the held-pipe leader starts");
            let exit_marker: std::path::PathBuf = root.join("held-leader-exited");
            assert!(
                wait_for_path(exit_marker.as_path(), Duration::from_secs(10)),
                "case {case_name} leader descendant writes its leader-gone marker"
            );
            let settled_after_leader: bool = running.is_settled();
            assert_eq!(
                settled_after_leader,
                expected["settledAfterLeaderExit"]
                    .as_bool()
                    .expect("expected settledAfterLeaderExit is a boolean"),
                "case {case_name} outcome stays open while a descendant holds the pipe"
            );
            running.kill_group().expect("the group kill succeeds");
            let after_kill: ProcessOutcome = running.outcome().await;
            assert_outcome(
                &after_kill,
                &expected["afterKill"],
                root,
                program,
                case_name,
            );
            assert_eq!(
                running.is_settled(),
                expected["settledAfterKill"]
                    .as_bool()
                    .expect("expected settledAfterKill is a boolean"),
                "case {case_name} settled after kill"
            );
            let remaining: usize = kill_active_groups().expect("cleanup lists active groups");
            let expected_remaining: u64 = expected["activeGroupsAfterKill"]
                .as_u64()
                .expect("expected activeGroupsAfterKill is a number");
            assert_eq!(
                remaining,
                usize::try_from(expected_remaining).expect("the expected count fits usize"),
                "case {case_name} active groups after kill"
            );
        }
        "kill-active-groups" => {
            let spec: CommandSpec = spec_from_input(input, root, program);
            let first = start_process(spec.clone()).expect("the first sleeper starts");
            let second = start_process(spec).expect("the second sleeper starts");
            let killed: usize = kill_active_groups().expect("the active group kill succeeds");
            let expected_killed: u64 = expected["killedCount"]
                .as_u64()
                .expect("expected killedCount is a number");
            assert_eq!(
                killed,
                usize::try_from(expected_killed).expect("the expected count fits usize"),
                "case {case_name} killed count"
            );
            let first_outcome: ProcessOutcome = first.outcome().await;
            let second_outcome: ProcessOutcome = second.outcome().await;
            assert_outcome(&first_outcome, &expected["first"], root, program, case_name);
            assert_outcome(
                &second_outcome,
                &expected["second"],
                root,
                program,
                case_name,
            );
            let remaining: usize = kill_active_groups().expect("the second cleanup succeeds");
            let expected_remaining: u64 = expected["remaining"]
                .as_u64()
                .expect("expected remaining is a number");
            assert_eq!(
                remaining,
                usize::try_from(expected_remaining).expect("the expected count fits usize"),
                "case {case_name} remaining active groups"
            );
        }
        _other => return Err(format!("case {case_name} has an unknown kind {kind}")),
    }
    return Ok(());
}

/// What:
///  Run every captured runner case against the native helper executable.
/// Why:
///  The committed corpus is the oracle for behavior,
///  errors and cleanup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of runnerFixture().cases) await runCapturedCase(testCase);
/// ```
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn captured_runner_cases_match_type_script_behavior() {
    let _guard = lock_runner().await;
    let fixture: Value = runner_fixture();
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("cases are a JSON array");
    let program = helper_binary();
    for case in cases {
        let root = fresh_root("concurrent-process-runner-");
        run_captured_case(case, root.path(), program.as_path())
            .await
            .expect("the captured runner case matches");
    }
    let remaining: usize = kill_active_groups().expect("no active group remains");
    assert_eq!(remaining, 0, "the runner suite leaves no active group");
}

/// What:
///  Check the Rust-only rejected start of `runBytes` and its ignored input.
/// Why:
///  The TypeScript `runBytes` leaves a spawn error uncaught and ignores input text;
///  the Rust boundary returns a typed error and keeps that input behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runBytes({ command: 'missing', args: [], cwd, env, input: 'ignored' });
/// ```
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn run_bytes_rejects_a_missing_command_and_ignores_input() {
    let _guard = lock_runner().await;
    let root = fresh_root("concurrent-process-run-bytes-");
    let program = helper_binary();
    let missing = CommandSpec {
        command: std::path::PathBuf::from("/nonexistent/monochromatic-no-such-command"),
        args: Vec::new(),
        cwd: root.path().to_path_buf(),
        env: std::collections::BTreeMap::new(),
        input: Some(String::from("ignored")),
    };
    let missing_error: String = match run_bytes(missing).await {
        Ok(_unexpected) => panic!("a missing command must return an error"),
        Err(message) => message,
    };
    assert_eq!(
        missing_error,
        "could not start /nonexistent/monochromatic-no-such-command"
    );
    let mut environment: std::collections::BTreeMap<String, String> =
        std::collections::BTreeMap::new();
    environment.insert(String::from("PATH"), String::from("/usr/bin:/bin"));
    let ignored = CommandSpec {
        command: program,
        args: vec![String::from("stdin-echo")],
        cwd: root.path().to_path_buf(),
        env: environment,
        input: Some(String::from("ignored text")),
    };
    let bytes: Vec<u8> = run_bytes(ignored)
        .await
        .expect("the input-echo command succeeds");
    assert_eq!(
        bytes,
        b"GOT:".to_vec(),
        "runBytes attaches the null device to stdin"
    );
}
