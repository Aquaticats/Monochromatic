//! Negative controls for the production runner's timeouts, descendants,
//! capture limit and backend refusals.

use crate::support;
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::select_guest_cli;
use git_policy_cli_container_tests::guest_execution_program_runner::{
    GuestHostCommandOutcome,
    SupervisorProgramRunner,
};
use git_policy_cli_container_tests::guest_execution_step_commands::{
    answer_of_host_command,
    read_log,
    run_quiet_step_command,
    run_step_command,
    run_visible_step_command,
};
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestHostCommandRequest,
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::output_capture::STEP_OUTPUT_LIMIT;
use serde_json::Value;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// Build one scripted answer array with a single object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [answer];
/// ```
fn one_answer(answer: Value) -> Value {
    // Wrap one answer object in its sequence list.
    // Why: The stand-in reads a list and repeats its last element.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [answer];
    // ```
    return Value::Array(vec![answer]);
}

/// Wait for one process to be gone and fail when it survived.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(isGone(pid)).toBe(true);
/// ```
fn assert_gone(
    pid: u32,
    what: &str,
) {
    // Check one process number through the shared bounded poll.
    // Why: A timeout must reap the whole group, descendants included.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(processIsGone(pid)).toBe(true);
    // ```
    assert!(
        support::process_is_gone(pid),
        "{what} process {pid} survived its step's bound"
    );
}

/// Read one written pid file as a number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number(readFileSync(path, 'utf8'));
/// ```
fn read_pid(path: &Path) -> u32 {
    // Parse the process number the stand-in wrote.
    // Why: The test checks each recorded child and descendant is gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Number(readFileSync(path, 'utf8'));
    // ```
    let text: String = fs::read_to_string(path).expect("pid file is readable");
    return text.trim().parse::<u32>().expect("pid file holds a number");
}

#[test]
fn timeout_stops_a_sigterm_ignoring_child_and_its_descendant() {
    // Run one step whose child ignores SIGTERM and starts a descendant.
    // Why: The bound kills the whole group, so neither survives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = await runStepCommand({ ..., timeoutMilliseconds: 2000 });
    // expect(status).toBe(-1);
    // ```
    let scratch: tempfile::TempDir = support::fresh_case("cleanup-step");
    let case_dir: &Path = scratch.path();
    let child_pid_path: std::path::PathBuf = case_dir.join("child.pid");
    let descendant_pid_path: std::path::PathBuf = case_dir.join("descendant.pid");
    let answer: Value = support::materialize(
        &support::object_of(vec![
            ("status", Value::from(0)),
            ("sleep_ms", Value::from(10_000)),
            ("ignore_sigterm", Value::Bool(true)),
            (
                "write_pid_to",
                Value::String(child_pid_path.to_string_lossy().into_owned()),
            ),
            (
                "spawn_descendant_pid_to",
                Value::String(descendant_pid_path.to_string_lossy().into_owned()),
            ),
        ]),
        case_dir,
    );
    support::write_stand_in(case_dir, "stand-in-step", &one_answer(answer));
    let mut runner: SupervisorProgramRunner =
        SupervisorProgramRunner::with_environment(support::environment_for(case_dir));
    let request: GuestStepCommandRequest = GuestStepCommandRequest {
        log_directory: case_dir.join("logs").to_string_lossy().into_owned(),
        program: String::from("stand-in-step"),
        argument_words: Vec::new(),
        log: String::from("step.log"),
        timeout_milliseconds: 2_000,
    };
    let status: i32 = run_step_command(&mut runner, &request).expect("step command answers");
    assert_eq!(status, -1, "the bound ended the step with minus one");
    let child_pid: u32 = read_pid(child_pid_path.as_path());
    let descendant_pid: u32 = read_pid(descendant_pid_path.as_path());
    assert_gone(child_pid, "the step child");
    assert_gone(descendant_pid, "the step descendant");
    let log_path = case_dir.join("logs").join("step.log");
    let log_metadata = fs::metadata(log_path.as_path()).expect("step log exists");
    assert_eq!(
        log_metadata.permissions().mode() & 0o777,
        0o600,
        "step log mode"
    );
}

#[test]
fn quiet_and_visible_timeouts_stop_their_children() {
    // Run one quiet and one visible step that outlive their bounds.
    // Why: Both stream shapes share the same group timeout and reap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(await runQuietStepCommand({ ..., timeoutMilliseconds: 2000 })).toBe(-1);
    // expect(await runVisibleStepCommand({ ..., timeoutMilliseconds: 2000 })).toBe(-1);
    // ```
    for (name, visible) in [("quiet", false), ("visible", true)] {
        let scratch: tempfile::TempDir = support::fresh_case(name);
        let case_dir: &Path = scratch.path();
        let pid_path: std::path::PathBuf = case_dir.join("child.pid");
        let answer: Value = support::materialize(
            &support::object_of(vec![
                ("status", Value::from(0)),
                ("sleep_ms", Value::from(10_000)),
                (
                    "write_pid_to",
                    Value::String(pid_path.to_string_lossy().into_owned()),
                ),
            ]),
            case_dir,
        );
        support::write_stand_in(case_dir, "stand-in-step", &one_answer(answer));
        let mut runner: SupervisorProgramRunner =
            SupervisorProgramRunner::with_environment(support::environment_for(case_dir));
        let request: GuestQuietCommandRequest = GuestQuietCommandRequest {
            program: String::from("stand-in-step"),
            argument_words: Vec::new(),
            timeout_milliseconds: 2_000,
        };
        let status: i32 = if visible {
            run_visible_step_command(&mut runner, &request).expect("visible step answers")
        } else {
            run_quiet_step_command(&mut runner, &request).expect("quiet step answers")
        };
        assert_eq!(status, -1, "{name} bound status");
        assert_gone(read_pid(pid_path.as_path()), name);
    }
}

#[test]
fn host_capture_past_the_limit_keeps_only_the_tail() {
    // Ask one host command to print past the shared capture limit.
    // Why: The supervisor keeps the tail and reports no start or timeout problem.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = await answerOfHostCommand({ ..., deadlineMilliseconds: 10_000 });
    // expect(outcome.stdout.length).toBe(STEP_OUTPUT_LIMIT);
    // ```
    let scratch: tempfile::TempDir = support::fresh_case("capture-limit");
    let case_dir: &Path = scratch.path();
    let count: u64 = u64::try_from(STEP_OUTPUT_LIMIT).expect("limit fits u64") + 4_096;
    let answer: Value = support::object_of(vec![
        ("status", Value::from(0)),
        ("stdout_byte", Value::String(String::from("a"))),
        ("stdout_count", Value::from(count)),
    ]);
    support::write_stand_in(case_dir, "stand-in-host", &one_answer(answer));
    let mut runner: SupervisorProgramRunner =
        SupervisorProgramRunner::with_environment(support::environment_for(case_dir));
    let request: GuestHostCommandRequest = GuestHostCommandRequest {
        program: String::from("stand-in-host"),
        args: Vec::new(),
        timeout_milliseconds: 10_000,
    };
    let outcome: GuestHostCommandOutcome =
        answer_of_host_command(&mut runner, &request).expect("host answer is returned");
    assert_eq!(outcome.status, 0);
    assert!(!outcome.timed_out);
    assert_eq!(outcome.problem, None);
    assert_eq!(outcome.stderr, "");
    assert_eq!(outcome.stdout.len(), STEP_OUTPUT_LIMIT);
    assert!(outcome.stdout.bytes().all(|byte| return byte == b'a'));
}

#[test]
fn missing_log_and_backend_refusals_are_typed() {
    // Read a missing log and select a backend that is absent or unknown.
    // Why: Rejected inputs answer the captured error class and sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(outcomeOf(() => readLog('/missing'))).toMatchObject({ ok: false });
    // expect(selectGuestCli(['run'], 'g', '/logs', undefined).backend.ok).toBe(false);
    // ```
    let scratch: tempfile::TempDir = support::fresh_case("refusals");
    let missing_path: std::path::PathBuf = scratch.path().join("missing.log");
    let read_outcome = read_log(missing_path.to_string_lossy().as_ref());
    let read_error = read_outcome.expect_err("missing log refuses");
    assert_eq!(read_error.name(), "Error");
    let missing_backend = select_guest_cli(&[String::from("run")], "guest-a", "/logs", None);
    let refusal = missing_backend.backend.expect_err("no backend refuses");
    assert_eq!(refusal.name(), "Error");
    assert!(refusal.message().contains("no backend named"));
    let unknown_backend =
        select_guest_cli(&[String::from("run")], "guest-a", "/logs", Some("hetzner"));
    let unknown = unknown_backend.backend.expect_err("unknown backend refuses");
    assert_eq!(unknown.name(), "Error");
    assert!(unknown.message().contains("hetzner"));
}
