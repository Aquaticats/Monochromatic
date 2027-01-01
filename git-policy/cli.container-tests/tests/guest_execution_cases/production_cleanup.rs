//! Negative controls for the production runner's timeouts,
//! descendants,
//! capture limit and backend refusals.

use crate::support;
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::select_guest_cli;
use git_policy_cli_container_tests::guest_execution_program_runner::{
    GuestHostCommandOutcome,
    SupervisorProgramRunner,
};
use git_policy_cli_container_tests::guest_execution_step_commands::{
    answer_of_host_command,
    capture_host_command,
    read_log,
    run_quiet_step_command,
    run_required_step_command,
    run_step_command,
    run_visible_step_command,
    status_of,
};
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestHostCommandRequest,
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
    step_text_of,
    timeout_refusal,
};
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::output_capture::STEP_OUTPUT_LIMIT;
use rustix::process::{
    Pid,
    Signal,
    kill_process,
    kill_process_group,
    test_kill_process,
};
use serde_json::Value;
use std::fs;
use std::io::Read;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{
    Child,
    Command,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// The bound of a step whose stand-in ends by itself,
/// in milliseconds:
/// far past what starting one takes on a slow machine,
/// so only a control that asks for an expiry meets one.
const LONGER_THAN_A_STAND_IN_TAKES: i64 = 120_000;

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

/// Stop one exact recorded fixture process group and process after a check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(-pid, 'SIGKILL');
/// ```
fn clean_up_recorded_process(pid: u32) {
    // Convert the recorded fixture number into a process identifier.
    // Why: Cleanup names only the number the fixture wrote, never a name or a scan.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const processId = pid;
    // ```
    let Ok(raw_pid) = i32::try_from(pid) else {
        return;
    };
    let Some(process_id) = Pid::from_raw(raw_pid) else {
        return;
    };
    // Stop the recorded group as well as the recorded process.
    // Why: A step leader owns the group, while a descendant's own number is exact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { process.kill(-pid, 'SIGKILL'); } catch {}
    // try { process.kill(pid, 'SIGKILL'); } catch {}
    // ```
    let _group_killed: Result<(), rustix::io::Errno> = kill_process_group(process_id, Signal::KILL);
    let _process_killed: Result<(), rustix::io::Errno> = kill_process(process_id, Signal::KILL);
}

/// Wait for one process to be gone and fail after cleaning up a survivor.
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
    if support::process_is_gone(pid) {
        return;
    }
    // Clean up only this fixture's recorded number before reporting failure.
    // Why: A regression must not leave its started process behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // killRecordedProcess(pid);
    // ```
    clean_up_recorded_process(pid);
    panic!("{what} process {pid} survived its step's bound");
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

/// Whether one exact recorded process number is still alive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(pid, 0);
/// ```
fn process_is_alive(pid: u32) -> bool {
    // Ask the kernel about the recorded number without signalling it.
    // Why: The signal control checks the child was alive before its interrupt.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { process.kill(pid, 0); return true; } catch { return false; }
    // ```
    let Some(process_id) = Pid::from_raw(pid as i32) else {
        return false;
    };
    return test_kill_process(process_id).is_ok();
}

/// Wait until one path exists,
/// or panic after a bounded wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (!existsSync(path)) await sleep(20);
/// ```
fn wait_for_path(
    path: &Path,
    what: &str,
) {
    // Poll for the fixture record under a ten second deadline.
    // Why: The signal test waits for both recorded process numbers before interrupting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await until(() => existsSync(path));
    // ```
    let deadline: Instant = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if path.exists() {
            return;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("{what} did not appear at {}", path.display());
}

/// Wait for one child process under a bounded deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ending = await endedWithin(child, 10_000);
/// ```
fn wait_for_child(child: &mut Child) -> std::process::ExitStatus {
    // Poll the child's status until it ends, killing it on timeout.
    // Why: A broken signal handler must fail its control instead of hanging it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await endedWithin(child, 10_000);
    // ```
    let deadline: Instant = Instant::now() + Duration::from_secs(10);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _killed: std::io::Result<()> = child.kill();
                    panic!("the live-step probe did not end after its signal");
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(error) => panic!("the live-step probe wait failed: {error}"),
        }
    }
}

/// Check that one step command timed out with the deadline refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(caught.name).toBe('GuestDriverError');
/// expect(caught.message).toBe(timeoutRefusal(step, timeout));
/// ```
fn assert_deadline_refusal(
    result: Result<i32, git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal>,
    step: &str,
    timeout_milliseconds: i64,
) {
    // Require the refusal class and the deadline sentence the step names.
    // Why: A timeout must stay distinct from a signal's minus-one status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refusal = result.error;
    // expect(refusal.name).toBe('GuestDriverError');
    // expect(refusal.message).toBe(timeoutRefusal(step, timeout));
    // ```
    let refusal = result.expect_err("a stopped step refuses instead of answering a status");
    assert_eq!(refusal.name(), "GuestDriverError");
    assert_eq!(
        refusal.message(),
        timeout_refusal(step, timeout_milliseconds)
    );
}

#[test]
fn timeout_stops_a_sigterm_ignoring_child_and_its_descendant_holding_a_pipe() {
    // Run one step whose child ignores SIGTERM and starts a pipe-holding descendant.
    // Why: The bound kills the whole group, so neither survives and the caller sees expiry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refusal = await runStepCommand({ ..., timeoutMilliseconds: 2000 }).catch(e => e);
    // expect(refusal.message).toContain('was still running after 2000 ms');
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
                "spawn_descendant_holding_pipe_pid_to",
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
    let result: Result<
        i32,
        git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal,
    > = run_step_command(&mut runner, &request);
    let step: String = step_text_of("stand-in-step", &request.argument_words);
    assert_deadline_refusal(result, step.as_str(), 2_000);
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
    // Why: Both stream shapes share the same group timeout refusal and reap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refusal = await runQuietStepCommand({ ..., timeoutMilliseconds: 2000 }).catch(e => e);
    // expect(refusal.message).toContain('was still running after 2000 ms');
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
        let result: Result<
            i32,
            git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal,
        > = if visible {
            run_visible_step_command(&mut runner, &request)
        } else {
            run_quiet_step_command(&mut runner, &request)
        };
        let step: String = step_text_of("stand-in-step", &request.argument_words);
        assert_deadline_refusal(result, step.as_str(), 2_000);
        assert_gone(read_pid(pid_path.as_path()), name);
    }
}

#[test]
fn required_step_timeout_refuses_with_deadline_and_writes_no_failed_copy() {
    // Run one required step past its bound and inspect the log folder.
    // Why: A deadline refusal propagates before the nonzero-status failed copy is made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refusal = await runRequiredStepCommand({ ..., timeoutMilliseconds: 2000 }).catch(e => e);
    // expect(refusal.name).toBe('GuestDriverError');
    // expect(existsSync(failedLog)).toBe(false);
    // ```
    let scratch: tempfile::TempDir = support::fresh_case("required-timeout");
    let case_dir: &Path = scratch.path();
    let answer: Value = support::materialize(
        &support::object_of(vec![
            ("status", Value::from(0)),
            ("sleep_ms", Value::from(10_000)),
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
    let result: Result<
        (),
        git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal,
    > = run_required_step_command(&mut runner, &request);
    let refusal = result.expect_err("a stopped required step refuses");
    let step: String = step_text_of("stand-in-step", &request.argument_words);
    assert_eq!(refusal.name(), "GuestDriverError");
    assert_eq!(refusal.message(), timeout_refusal(step.as_str(), 2_000));
    let log_path = case_dir.join("logs").join("step.log");
    let log_metadata = fs::metadata(log_path.as_path()).expect("step log exists");
    assert_eq!(
        log_metadata.permissions().mode() & 0o777,
        0o600,
        "step log mode"
    );
    let failed_path = case_dir.join("logs").join("step.log.failed");
    assert!(
        !failed_path.exists(),
        "a deadline refusal writes no failed log copy"
    );
}

#[test]
fn exit_status_signal_and_start_refusal_stay_distinct_from_timeout() {
    // Run successful, failed, signaled and unstartable steps and host queries.
    // Why: Each ending keeps the record its TypeScript caller reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(await runStepCommand({ answers: [{ status: 7 }] })).toBe(7);
    // expect(await runStepCommand({ answers: [{ signal: 'SIGTERM' }] })).toBe(-1);
    // ```
    // Failed exit keeps its status and writes both streams to its log.
    // Why: A nonzero command is not a timeout or refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = await runStepCommand({ program: 'stand-in-step', log: 'failed.log', timeoutMilliseconds: 2000 });
    // ```
    let scratch: tempfile::TempDir = support::fresh_case("outcomes");
    let case_dir: &Path = scratch.path();
    let failed_answer: Value = support::materialize(
        &support::object_of(vec![
            ("status", Value::from(7)),
            ("stdout", Value::String(String::from("failed out\n"))),
            ("stderr", Value::String(String::from("failed err\n"))),
        ]),
        case_dir,
    );
    support::write_stand_in(case_dir, "stand-in-failed", &one_answer(failed_answer));
    let signaled_answer: Value = support::materialize(
        &support::object_of(vec![
            ("status", Value::from(0)),
            ("signal", Value::String(String::from("SIGTERM"))),
        ]),
        case_dir,
    );
    support::write_stand_in(case_dir, "stand-in-signaled", &one_answer(signaled_answer));
    let host_answer: Value = support::materialize(
        &support::object_of(vec![
            ("status", Value::from(5)),
            ("stdout", Value::String(String::from("host out\n"))),
            ("stderr", Value::String(String::from("host err\n"))),
        ]),
        case_dir,
    );
    support::write_stand_in(case_dir, "stand-in-host", &one_answer(host_answer));
    let host_signal_answer: Value = support::materialize(
        &support::object_of(vec![
            ("status", Value::from(0)),
            ("signal", Value::String(String::from("SIGTERM"))),
        ]),
        case_dir,
    );
    support::write_stand_in(
        case_dir,
        "stand-in-host-signal",
        &one_answer(host_signal_answer),
    );
    let mut runner: SupervisorProgramRunner =
        SupervisorProgramRunner::with_environment(support::environment_for(case_dir));
    let failed_request: GuestStepCommandRequest = GuestStepCommandRequest {
        log_directory: case_dir.join("logs").to_string_lossy().into_owned(),
        program: String::from("stand-in-failed"),
        argument_words: Vec::new(),
        log: String::from("failed.log"),
        timeout_milliseconds: LONGER_THAN_A_STAND_IN_TAKES,
    };
    let failed_status: i32 =
        run_step_command(&mut runner, &failed_request).expect("a failed exit answers its status");
    assert_eq!(failed_status, 7);
    let log_text: String = fs::read_to_string(case_dir.join("logs").join("failed.log"))
        .expect("failed log is readable");
    assert_eq!(log_text, "failed out\nfailed err\n");
    let signaled_request: GuestStepCommandRequest = GuestStepCommandRequest {
        log_directory: case_dir.join("logs").to_string_lossy().into_owned(),
        program: String::from("stand-in-signaled"),
        argument_words: Vec::new(),
        log: String::from("signaled.log"),
        timeout_milliseconds: LONGER_THAN_A_STAND_IN_TAKES,
    };
    let signaled_status: i32 = run_step_command(&mut runner, &signaled_request)
        .expect("a signaled step answers minus one");
    assert_eq!(signaled_status, -1);
    let missing_request: GuestStepCommandRequest = GuestStepCommandRequest {
        log_directory: case_dir.join("logs").to_string_lossy().into_owned(),
        program: String::from("absent-program"),
        argument_words: Vec::new(),
        log: String::from("missing.log"),
        timeout_milliseconds: LONGER_THAN_A_STAND_IN_TAKES,
    };
    let missing_refusal =
        run_step_command(&mut runner, &missing_request).expect_err("an unstartable step refuses");
    assert_eq!(missing_refusal.name(), "Error");
    assert!(!missing_refusal.message().is_empty());
    let host_failed_request: GuestHostCommandRequest = GuestHostCommandRequest {
        program: String::from("stand-in-host"),
        args: Vec::new(),
        timeout_milliseconds: LONGER_THAN_A_STAND_IN_TAKES,
    };
    let host_failed: GuestHostCommandOutcome =
        answer_of_host_command(&mut runner, &host_failed_request)
            .expect("a failed host command returns its outcome");
    assert_eq!(host_failed.status, 5);
    assert!(!host_failed.timed_out);
    assert_eq!(host_failed.problem, None);
    assert_eq!(host_failed.stdout, "host out\n");
    assert_eq!(host_failed.stderr, "host err\n");
    let host_signal_request: GuestHostCommandRequest = GuestHostCommandRequest {
        program: String::from("stand-in-host-signal"),
        args: Vec::new(),
        timeout_milliseconds: LONGER_THAN_A_STAND_IN_TAKES,
    };
    let host_signal: GuestHostCommandOutcome =
        answer_of_host_command(&mut runner, &host_signal_request)
            .expect("a signaled host command returns its outcome");
    assert_eq!(host_signal.status, -1);
    assert!(!host_signal.timed_out);
    assert_eq!(host_signal.problem, None);
    let host_missing_request: GuestHostCommandRequest = GuestHostCommandRequest {
        program: String::from("absent-program"),
        args: Vec::new(),
        timeout_milliseconds: LONGER_THAN_A_STAND_IN_TAKES,
    };
    let host_missing: GuestHostCommandOutcome =
        answer_of_host_command(&mut runner, &host_missing_request)
            .expect("an unstartable host command returns its problem");
    assert_eq!(host_missing.status, -1);
    assert!(!host_missing.timed_out);
    assert!(host_missing.problem.is_some());
}

#[test]
fn host_timeout_reports_expiry_preserves_partial_output_and_stops_the_group() {
    // Ask one host command to print, ignore SIGTERM, start a pipe-holding descendant and sleep.
    // Why: A host timeout keeps its output, names expiry, and leaves neither process behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = await answerOfHostCommand({ ..., timeoutMilliseconds: 2000 });
    // expect(outcome).toEqual({ status: -1, stdout: 'partial out\n', stderr: 'partial err\n', timedOut: true });
    // ```
    let scratch: tempfile::TempDir = support::fresh_case("host-timeout");
    let case_dir: &Path = scratch.path();
    let child_pid_path: std::path::PathBuf = case_dir.join("child.pid");
    let descendant_pid_path: std::path::PathBuf = case_dir.join("descendant.pid");
    let answer: Value = support::materialize(
        &support::object_of(vec![
            ("status", Value::from(0)),
            ("sleep_ms", Value::from(10_000)),
            ("ignore_sigterm", Value::Bool(true)),
            ("stdout", Value::String(String::from("partial out\n"))),
            ("stderr", Value::String(String::from("partial err\n"))),
            (
                "write_pid_to",
                Value::String(child_pid_path.to_string_lossy().into_owned()),
            ),
            (
                "spawn_descendant_holding_pipe_pid_to",
                Value::String(descendant_pid_path.to_string_lossy().into_owned()),
            ),
        ]),
        case_dir,
    );
    support::write_stand_in(case_dir, "stand-in-host", &one_answer(answer));
    let mut runner: SupervisorProgramRunner =
        SupervisorProgramRunner::with_environment(support::environment_for(case_dir));
    let request: GuestHostCommandRequest = GuestHostCommandRequest {
        program: String::from("stand-in-host"),
        args: Vec::new(),
        timeout_milliseconds: 2_000,
    };
    let outcome: GuestHostCommandOutcome = answer_of_host_command(&mut runner, &request)
        .expect("a timed-out host command returns its outcome");
    assert_eq!(outcome.status, -1);
    assert!(outcome.timed_out);
    assert_eq!(outcome.problem, None);
    assert_eq!(outcome.stdout, "partial out\n");
    assert_eq!(outcome.stderr, "partial err\n");
    let child_pid: u32 = read_pid(child_pid_path.as_path());
    let descendant_pid: u32 = read_pid(descendant_pid_path.as_path());
    assert_gone(child_pid, "the host child");
    assert_gone(descendant_pid, "the host descendant");
}

#[test]
fn status_and_capture_host_callers_preserve_their_own_timeout_outcomes() {
    // Ask one timeout question through statusOf and captureHostCommand.
    // Why: These callers keep their smaller answers (minus one and partial stdout).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(await statusOf({ ..., timeoutMilliseconds: 2000 })).toBe(-1);
    // expect(await captureHostCommand({ ..., timeoutMilliseconds: 2000 })).toBe('partial\n');
    // ```
    let scratch: tempfile::TempDir = support::fresh_case("host-callers");
    let case_dir: &Path = scratch.path();
    let answer: Value = support::materialize(
        &support::object_of(vec![
            ("status", Value::from(0)),
            ("sleep_ms", Value::from(10_000)),
            ("stdout", Value::String(String::from("partial\n"))),
        ]),
        case_dir,
    );
    support::write_stand_in(case_dir, "stand-in-host", &one_answer(answer));
    let mut runner: SupervisorProgramRunner =
        SupervisorProgramRunner::with_environment(support::environment_for(case_dir));
    let request: GuestHostCommandRequest = GuestHostCommandRequest {
        program: String::from("stand-in-host"),
        args: Vec::new(),
        timeout_milliseconds: 2_000,
    };
    let status: i32 = status_of(&mut runner, &request).expect("statusOf answers minus one");
    assert_eq!(status, -1);
    let captured: String =
        capture_host_command(&mut runner, &request).expect("captureHostCommand answers its stdout");
    assert_eq!(captured, "partial\n");
}

#[test]
fn interrupted_driver_stops_a_sigterm_ignoring_step_and_its_pipe_holding_descendant() {
    // Start the live-step probe with one real step that ignores SIGTERM and has a descendant.
    // Why: An interrupted driver stops every live step group and ends by the signal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.kill(-driver.pid, 'SIGTERM');
    // expect(ended.signal).toBe('SIGTERM');
    // expect(processIsGone(stepPid)).toBe(true);
    // ```
    let scratch: tempfile::TempDir = support::fresh_case("interrupt-step");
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
                "spawn_descendant_holding_pipe_pid_to",
                Value::String(descendant_pid_path.to_string_lossy().into_owned()),
            ),
        ]),
        case_dir,
    );
    support::write_stand_in(case_dir, "stand-in-step", &one_answer(answer));
    let arguments: Vec<String> = vec![
        String::from("--mode"),
        String::from("one-step"),
        String::from("--log-dir"),
        case_dir.join("logs").to_string_lossy().into_owned(),
        String::from("--log"),
        String::from("step.log"),
        String::from("--program"),
        String::from("stand-in-step"),
        String::from("--timeout-ms"),
        String::from("7200000"),
    ];
    let mut probe_command: Command =
        Command::new(env!("CARGO_BIN_EXE_guest_execution_live_step_probe"));
    probe_command
        .args(arguments.as_slice())
        .env_clear()
        .envs(support::environment_for(case_dir))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // SAFETY: `setpgid` and error conversion are async-signal-safe; the child touches no parent memory.
    unsafe {
        probe_command.pre_exec(|| {
            rustix::process::setpgid(None, None).map_err(std::io::Error::from)?;
            return Ok(());
        });
    }
    let mut probe: Child = probe_command.spawn().expect("live-step probe starts");
    let probe_pid: u32 = probe.id();
    wait_for_path(child_pid_path.as_path(), "the step child pid file");
    wait_for_path(
        descendant_pid_path.as_path(),
        "the step descendant pid file",
    );
    let child_pid: u32 = read_pid(child_pid_path.as_path());
    let descendant_pid: u32 = read_pid(descendant_pid_path.as_path());
    assert!(
        process_is_alive(child_pid),
        "the step child was alive before the signal"
    );
    assert!(
        process_is_alive(descendant_pid),
        "the step descendant was alive before the signal"
    );
    let Some(probe_process) = Pid::from_raw(probe_pid as i32) else {
        panic!("the probe has a process number");
    };
    let _sent: Result<(), rustix::io::Errno> = kill_process_group(probe_process, Signal::TERM);
    let status: std::process::ExitStatus = wait_for_child(&mut probe);
    let mut stderr_text: String = String::new();
    if let Some(mut pipe) = probe.stderr.take() {
        let _read: std::io::Result<usize> = pipe.read_to_string(&mut stderr_text);
    }
    assert_eq!(
        status.signal(),
        Some(Signal::TERM.as_raw()),
        "the probe ends by SIGTERM"
    );
    assert!(stderr_text.contains("git-policy guest step: SIGTERM"));
    assert!(stderr_text.contains(&format!("process group {child_pid}")));
    assert_gone(child_pid, "the interrupted step child");
    assert_gone(descendant_pid, "the interrupted step descendant");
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
    let unknown = unknown_backend
        .backend
        .expect_err("unknown backend refuses");
    assert_eq!(unknown.name(), "Error");
    assert!(unknown.message().contains("hetzner"));
}
