//! What:
//! Unit tests of the real runner,
//! on harmless programs a control starts:
//! what it captures,
//! what it reports when the program cannot start,
//! the environment and the working directory it gives,
//! what it does with an answer that comes before or after a deadline,
//! and that a refused wait line does not end the command.
//! Why:
//! This is the only code that starts a real program,
//! so its controls are the ones that show the shipped bound is the one the constant names
//! and that an answer just past a deadline is never read as the answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-runner-that-starts-a-real-program-tests.ts
//! test('the real runner captures output and the exit code', () => { ... });
//! ```

/// Imports `BTreeMap` from `std::collections`,
/// the environment a control passes to replace the inherited one.
use std::collections::BTreeMap;
/// Imports `Duration` from `std::time`,
/// the deadline each control gives its request.
use std::time::Duration;

/// Imports the two fixtures and the stand-ins a control starts or reads them with,
/// which the shared file declares.
use super::the_stand_ins_the_controls_of_a_wait_share_tests::{
    A_PROGRAM_THAT_DOES_NOT_ANSWER_IN_TIME,
    THE_PROGRAM_THAT_ANSWERS_INSIDE_THE_BOUND,
    THE_PROGRAM_THAT_DOES_NOT_ANSWER_IN_TIME,
    assert_the_fixture_ran,
    the_fixture_with_standard_error_on,
    the_lines_said,
};
/// Imports what these controls use from `super`:
/// the real runner,
/// the request,
/// the outcome type,
/// the state a program ends in,
/// and the seam whose method each control calls.
use super::{
    ProcessRunner,
    RunOutcome,
    RunRequest,
    Runner,
    TheEndOfAProgram,
};
/// Imports the directory a control starts a program in,
/// which is a scratch folder of its own.
use crate::test_scratch::scratch;

#[test]
fn the_real_runner_captures_output_and_the_exit_code() {
    let outcome = ProcessRunner.run(&RunRequest::new(
        "sh",
        &["-c", "echo out; echo err 1>&2; exit 3"],
    ));
    assert_eq!(outcome.stdout, "out\n");
    assert_eq!(outcome.stderr, "err\n");
    assert_eq!(outcome.code, 3);
    assert!(!outcome.succeeded());
    assert_eq!(outcome.failure_text(), "err");
}

#[test]
fn a_program_that_cannot_start_reports_code_one_and_the_reason() {
    let outcome = ProcessRunner.run(&RunRequest::new(
        "/nonexistent/definitely-not-a-program",
        &[],
    ));
    assert_eq!(outcome.code, 1);
    assert!(
        outcome
            .stderr
            .contains("cannot start /nonexistent/definitely-not-a-program"),
        "{}",
        outcome.stderr
    );
}

#[test]
fn an_explicit_environment_replaces_the_inherited_one() {
    let mut env = BTreeMap::new();
    env.insert("ONLY_THIS".to_string(), "yes".to_string());
    env.insert("PATH".to_string(), "/usr/bin:/bin".to_string());
    let outcome = ProcessRunner
        .run(&RunRequest::new("sh", &["-c", "echo \"$ONLY_THIS:${HOME:-unset}\""]).with_env(env));
    assert_eq!(outcome.stdout, "yes:unset\n");
}

#[test]
fn the_working_directory_is_honoured() {
    let directory = scratch();
    let outcome =
        ProcessRunner.run(&RunRequest::new("pwd", &[]).with_cwd(directory.path().to_path_buf()));
    let printed = std::fs::canonicalize(outcome.stdout.trim()).expect("a real directory");
    assert_eq!(
        printed,
        std::fs::canonicalize(directory.path()).expect("a real directory")
    );
}

/// What:
/// The line the shipped runner prints for a wait that passes its own bound,
/// read from the standard error of a process that ran it.
/// Why:
/// The controls above pass their own bound and their own sink,
/// so none of them holds that the shipped program prints the line at all or that its bound is reachable;
/// this one starts the fixture with nothing changed.
#[test]
fn the_shipped_runner_names_a_program_whose_answer_passes_the_bound() {
    let output =
        std::process::Command::new(std::env::current_exe().expect("the test binary's own path"))
            .arg("--exact")
            .arg(THE_PROGRAM_THAT_DOES_NOT_ANSWER_IN_TIME)
            .arg("--ignored")
            .arg("--nocapture")
            .arg("--test-threads=1")
            .output()
            .expect("start the fixture the shipped runner waits for");
    assert!(
        output.status.success(),
        "the fixture's own wait ended with an answer: {:?} {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    let printed: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(
        printed.contains(&format!(
            "still waiting for `sh -c {A_PROGRAM_THAT_DOES_NOT_ANSWER_IN_TIME}` to answer"
        )),
        "the shipped runner names the program it waits for: {printed}"
    );
    assert_eq!(
        printed.matches("still waiting for").count(),
        1,
        "one line however long the wait lasts: {printed}"
    );
}

/// What:
/// Starts the fixture named by `exact_test` in a process of its own and answers what it printed.
/// Why:
/// The shipped bound is read from the standard error of whichever process runs the fixture,
/// so the control starts this test binary again on the one fixture test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theShippedRunnerFixtureOutput(exactTest: string): Output { return spawnSync(process.execPath, ['--exact', exactTest, '--ignored', '--nocapture', '--test-threads=1']); }
/// ```
fn the_shipped_runner_fixture_output(exact_test: &str) -> std::process::Output {
    return monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::passed(
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest {
            exact_test,
            ignored: true,
            ..monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest::default()
        },
    );
}

/// What:
/// The shipped runner says nothing about an answer that took less than its bound,
/// read from the standard error of a process that ran it.
/// Why:
/// The controls above pass their own bound and their own sink,
/// and the one control that pins the shipped bound reads the constant rather than the value the shipped call passes,
/// so `ProcessRunner::run` passing 600 ms,
/// or the constant divided by four,
/// left every one of them green while the line appeared for answers the record calls ordinary.
/// This control starts the shipped runner with nothing changed and an answer of about one second,
/// so a bound below that shows up as a line the record says must not be there.
#[test]
fn the_shipped_runner_is_silent_for_a_program_that_answers_inside_the_bound() {
    let output = the_shipped_runner_fixture_output(THE_PROGRAM_THAT_ANSWERS_INSIDE_THE_BOUND);
    assert!(
        output.status.success(),
        "the fixture's own wait ended with an answer: {:?} {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    let printed: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(
        !printed.contains("still waiting for"),
        "an answer inside the bound prints no line about waiting: {printed}"
    );
}

/// What:
/// A child test name that matches no test is refused rather than reported as a silent fixture.
/// Why:
/// The child test binary exits successfully when its exact filter matches nothing,
/// so the helper must fail with the words saying the child test ran no test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => theShippedRunnerFixtureOutput('toolchain::runner::no_such_test')).toThrow(/ran no test/);
/// ```
#[test]
fn a_missing_child_test_name_is_refused() {
    // The missing name is one no test of this binary answers to.
    let missing: &str = "toolchain::runner::no_such_test";
    let outcome = std::panic::catch_unwind(|| {
        return the_shipped_runner_fixture_output(missing);
    });
    let payload = outcome.expect_err("a missing child test name is refused");
    let message: String = crate::test_scratch::what_a_panic_said(payload);
    assert!(
        message.contains(&format!(
            "the child test {missing} ran no single passing test"
        )),
        "the refusal names the test that ran no single passing test: {message}"
    );
}

// region A question with a deadline is ended at it

/// What:
/// A question whose answer comes before the deadline is read as the answer:
/// no stream is dropped,
/// nothing is ended,
/// and nothing is said about waiting.
/// Why:
/// The deadline exists for an answer that never comes;
/// a command that ended an ordinary answer would report an honest `rustup` as unreadable,
/// so the state just inside the bound has to be the ordinary one.
#[test]
fn an_answer_just_inside_the_deadline_is_read_as_the_answer() {
    let request: RunRequest = RunRequest::new("sh", &["-c", "sleep 0.05; echo answered"])
        .with_deadline(Duration::from_millis(400));
    let (said, say) = the_lines_said();
    let outcome: RunOutcome = ProcessRunner.run(&request);
    assert_eq!(
        outcome.end,
        TheEndOfAProgram::EndedOnItsOwn,
        "an answer inside the deadline is an answer: {outcome:?}"
    );
    assert_eq!(outcome.stdout, "answered\n", "{outcome:?}");
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert!(
        said.borrow().is_empty(),
        "an answer inside the deadline says nothing about waiting: {:?}",
        said.borrow().join(" ")
    );
    let _ = say;
}

/// What:
/// A question answered after its deadline is ended,
/// and what it printed on the way is not read as its answer.
/// Why:
/// The rule the owner's answer chose is that the question ends at the deadline;
/// a program that printed its answer just too late has given no answer to this command,
/// and a caller that read the bytes would act on a reply the bound rejected.
#[test]
fn an_answer_just_outside_the_deadline_is_ended_and_carries_no_stream() {
    let request: RunRequest = RunRequest::new("sh", &["-c", "sleep 0.3; echo answered"])
        .with_deadline(Duration::from_millis(40));
    let outcome: RunOutcome = ProcessRunner.run(&request);
    assert!(
        outcome.end.the_deadline_ended_it(),
        "a late answer is no answer: {outcome:?}"
    );
    assert_eq!(outcome.stdout, "", "no answer is carried: {outcome:?}");
    assert_eq!(outcome.stderr, "", "no diagnostic is carried: {outcome:?}");
    assert_eq!(
        outcome.code, 1,
        "the ended question is a failure: {outcome:?}"
    );
    assert!(!outcome.succeeded(), "{outcome:?}");
}

/// What:
/// A program that printed its answer and then stayed is ended,
/// and the answer it printed is not read.
/// Why:
/// The bound is on the question's end,
/// not on its first line:
/// a program still running after the deadline has not finished answering,
/// and this is the state where a partly read stream would look most like an answer.
#[test]
fn a_program_that_answers_after_it_was_ended_is_never_read_as_an_answer() {
    let request: RunRequest = RunRequest::new("sh", &["-c", "echo answered; sleep 3"])
        .with_deadline(Duration::from_millis(40));
    let outcome: RunOutcome = ProcessRunner.run(&request);
    assert!(
        outcome.end.the_deadline_ended_it(),
        "a program that has not ended has not answered: {outcome:?}"
    );
    assert_eq!(
        outcome.stdout, "",
        "the bytes it printed before the deadline are not its answer: {outcome:?}"
    );
}

/// What:
/// A wait past the shipped bound whose line standard error refuses
/// (`/dev/full`,
/// an open stream that answers every write `ENOSPC`) still ends with the program's answer and a successful command.
/// Why:
/// `0.2.7-alpha.20` wrote the line with `eprintln!`,
/// which panics on a write error,
/// and the release profile sets `panic = "abort"`,
/// so an install whose standard error was a full disk stopped with `SIGABRT` at the first program
/// that took more than 2 s.
/// The line is a courtesy and not the command's result,
/// so the command has to finish in this state as it did in `0.2.7-alpha.19`.
#[test]
fn a_wait_notice_a_full_standard_error_refuses_does_not_end_the_command() {
    // What: `/dev/full` opened for writing: the one stream on this machine that is open and refuses
    //  every byte with `ENOSPC`.
    // Why: the defect needs a stream that answers an error rather than a closed descriptor,
    //  because the standard library ignores a closed one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const full = fs.openSync('/dev/full', 'w');
    // ```
    let full = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("/dev/full is open for writing on this machine");
    let output = the_fixture_with_standard_error_on(std::process::Stdio::from(full));
    assert_the_fixture_ran(&output);
}

/// What:
/// A wait past the shipped bound whose line a pipe refuses
/// (a pipe whose reader has left:
/// every write answers `EPIPE`) still ends with the program's answer and a successful command.
/// Why:
/// A caller that stops reading (`| head`,
/// a wrapper that exits) leaves exactly this stream,
/// and `0.2.7-alpha.20` ended such an install with `SIGABRT` at the first long wait.
#[test]
fn a_wait_notice_a_departed_reader_refuses_does_not_end_the_command() {
    // What: the fixture started with a pipe for its standard error, which the next line then closes
    //  on this side (dropping the read end is what makes the writer answer `EPIPE`).
    // Why: this is the state a pipeline creates when its reader exits early,
    //  and it is the second state the release aborted in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn(exe, args, { stdio: ['ignore', 'pipe', 'pipe'] });
    // child.stderr.destroy();
    // ```
    let mut child =
        std::process::Command::new(std::env::current_exe().expect("the test binary's own path"))
            .arg("--exact")
            .arg(THE_PROGRAM_THAT_DOES_NOT_ANSWER_IN_TIME)
            .arg("--ignored")
            .arg("--nocapture")
            .arg("--test-threads=1")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("start the fixture the shipped runner waits for");
    // What: `child.stderr.take()` takes the read end out of the child handle and the discard drops it,
    //  which closes the only reader the pipe had.
    // Why: the fixture keeps the write end and must meet a refusal on its first line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // child.stderr.destroy();
    // ```
    let _ = child.stderr.take();
    let output = child
        .wait_with_output()
        .expect("read what the fixture printed");
    assert_the_fixture_ran(&output);
}

// region The wait after a stop is bounded, and each bound cites its measurement
