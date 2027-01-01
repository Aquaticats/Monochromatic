//! What:
//!  A Git step of a commit that runs past its bound is stopped,
//! the commit says which step,
//! its class and the bound,
//!  and the repository recovers.
//! Why:
//!  The bound used to be 30 minutes for every step,
//! so a stalled step held a commit for as long as a stalled repack.
//!  Each control starts a real wrapped commit under `strace` with a delay on the return of every `execve`
//!  (the start of the wrapper's own Git children),
//! and a bound shorter than that delay,
//! so the first step the wrapper watches outlasts it;
//! the invariants are those of the fault tables (`binary_fault_support.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await injectAndExpectRecovery({ call: 'execve', delayMs: boundMs + margin, env: { CLI_GIT_CHILD_WAIT_SECONDS: bound } });
//! ```

use super::commit::{
    packs_a_directory_holds_complete,
    remove_settled,
    run_commit,
};
use super::fault::{
    COMMIT_ARGUMENTS,
    Effect,
    Injection,
    Ran,
    When,
    run_injected_with_environment,
    staged_repository,
    traced,
    verify_recovery_with_the_packs_before,
};
use super::strace::strace_available_or_acknowledged;
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::output_capture::{
    Capture,
    STEP_OUTPUT_LIMIT,
};
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::kinds_of_git_step::{
    CHILD_WAIT_VARIABLE,
    ChildClass,
    class_of,
};
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE;
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::{
    Child,
    Command,
    ExitStatus,
    Output,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// How Git's answer to `--version` begins.
const VERSION_ANSWER: &str = "git version ";

/// How long the look for Git's answer rests between two reads.
const POLL: Duration = Duration::from_millis(5);

/// What:
/// Run the version query with the selected operation refused in the wrapper.
/// Why:
/// The real Git writes its version whether or not the wrapper can wait for it,
/// at times after the wrapper has ended.
/// A failed wait must preserve that evidence and a refused start must not invent it,
/// so the read goes on until standard output begins with `answer`,
/// or the command's bound has passed again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = await inject({ command: ['git', '--version'], operation, error });
/// ```
fn version_with_a_refusal(
    fixture: &Fixture,
    operation: &'static str,
    error: &'static str,
    answer: &str,
) -> Ran {
    let fault: Injection = Injection {
        syscall: operation,
        effect: Effect::Fail(error),
        when: When::FromNth(1),
        follow_forks: false,
    };
    let capture: Capture = Capture::new().expect("the files for the output are made");
    let (standard_output, standard_error) = capture
        .stdio()
        .expect("the files are handed to the command");
    let trace: PathBuf = fixture.root.join(format!("trace-{error}.txt"));
    let mut command: Command = traced(
        fixture,
        fixture.root.as_path(),
        &["--version"],
        operation,
        Some(&fault),
        false,
        trace.as_path(),
    );
    command
        .stdin(Stdio::null())
        .stdout(standard_output)
        .stderr(standard_error);
    let ceiling: Duration = crate::support_observation_bound::line_bound_of(&command).kept;
    let child: Child = spawn_owned(&mut command).expect("the traced command starts");
    let status: ExitStatus = wait_within(child, ceiling).expect("the traced command ends");
    // A Git the wrapper could not wait for may print after the wrapper has ended.
    let ended: Instant = Instant::now();
    while !capture
        .snapshot(STEP_OUTPUT_LIMIT)
        .stdout
        .starts_with(answer.as_bytes())
        && ended.elapsed() < ceiling
    {
        std::thread::sleep(POLL);
    }
    let captured = capture.snapshot(STEP_OUTPUT_LIMIT);
    let ran: Ran = Ran {
        output: Output {
            status,
            stdout: captured.stdout,
            stderr: captured.stderr,
        },
        trace: std::fs::read_to_string(&trace).unwrap_or_default(),
    };
    assert!(
        ran.injected(),
        "the wrapper never met {error} at {operation}: {} {}",
        ran.trace,
        ran.text()
    );
    assert_eq!(ran.code(), ENGINE_FAILURE_EXIT_CODE, "{}", ran.text());
    return ran;
}

/// A real refusal to create a process says why the program never ran.
#[test]
fn a_version_start_refused_for_lack_of_processes_names_the_limit() {
    let label: &str = "version-start-refused";
    if !strace_available_or_acknowledged(label) {
        return;
    }
    let fixture: Fixture = fixture(label);
    let ran: Ran = version_with_a_refusal(&fixture, "clone,clone3", "EAGAIN", "");
    let stderr = String::from_utf8_lossy(ran.output.stderr.as_slice());
    assert!(ran.output.stdout.is_empty(), "{}", ran.text());
    assert!(
        stderr.contains("cannot start")
            && stderr.contains("The start was refused")
            && stderr.contains("ms after the first refusal")
            && stderr.contains("Requested pauses totalled")
            && stderr.contains("TasksMax")
            && stderr.contains("no Git command ran")
            && !stderr.contains("reinstall"),
        "{stderr}"
    );
}

/// A wait can fail after Git has started and written its answer.
#[test]
fn a_version_wait_failure_keeps_the_output_and_never_denies_the_start() {
    let label: &str = "version-wait-failed";
    if !strace_available_or_acknowledged(label) {
        return;
    }
    let fixture: Fixture = fixture(label);
    let ran: Ran = version_with_a_refusal(&fixture, "wait4,waitid", "ECHILD", VERSION_ANSWER);
    let stdout = String::from_utf8_lossy(ran.output.stdout.as_slice());
    let stderr = String::from_utf8_lossy(ran.output.stderr.as_slice());
    assert!(stdout.starts_with(VERSION_ANSWER), "{}", ran.text());
    assert!(
        stderr.contains("started")
            && stderr.contains("exit status")
            && !stderr.contains("cannot start")
            && !stderr.contains("no Git command ran")
            && !stderr.contains("reinstall"),
        "{stderr}"
    );
}

/// The bound the control sets,
/// in seconds:
/// the smallest the variable accepts.
const BOUND_SECONDS: u64 = 1;

/// How long the start of each Git child is delayed beyond the bound,
/// in seconds.
const MARGIN_SECONDS: u64 = 1;

/// The commit with the bound set and the notice interval at its smallest,
/// so a notice precedes the stop.
fn bounded_commit(
    fixture: &Fixture,
    repo: &std::path::Path,
    label: &str,
) -> Ran {
    let fault: Injection = Injection {
        syscall: "execve",
        effect: Effect::SlowReturn((BOUND_SECONDS + MARGIN_SECONDS) * 1_000_000),
        when: When::FromNth(1),
        follow_forks: true,
    };
    let bound: String = BOUND_SECONDS.to_string();
    // The notice interval equals the bound, so the grace, which never passes the interval, is at most the bound.
    return run_injected_with_environment(
        fixture,
        repo,
        label,
        COMMIT_ARGUMENTS,
        &fault,
        &[
            (CHILD_WAIT_VARIABLE, bound.as_str()),
            ("CLI_GIT_WAIT_NOTICE_SECONDS", bound.as_str()),
        ],
    );
}

/// A watched step that outlasts the bound is stopped;
/// the commit fails naming the bound,
/// the class and the variable,
///  and the next command recovers.
#[test]
fn a_git_step_past_its_bound_fails_the_commit_and_names_the_class() {
    if !strace_available_or_acknowledged(
        "a_git_step_past_its_bound_fails_the_commit_and_names_the_class",
    ) {
        return;
    }
    let fixture: Fixture = fixture("child-bound");
    let repo: PathBuf = staged_repository(&fixture, "repo");
    // The packs the pack directory holds complete before the faulted command starts.
    let packs_before: Vec<String> =
        packs_a_directory_holds_complete(repo.join(".git/objects/pack").as_path());
    let ran: Ran = bounded_commit(&fixture, repo.as_path(), "child-bound");
    let text: String = ran.text();
    assert!(
        ran.injected(),
        "no start was delayed, so nothing was tested: {text}"
    );
    assert_ne!(ran.code(), 0, "a stopped step must fail the commit: {text}");
    assert!(
        text.contains(
            format!("showed no sign of work for {BOUND_SECONDS} seconds and was stopped").as_str()
        ),
        "{text}"
    );
    assert!(text.contains(CHILD_WAIT_VARIABLE), "{text}");
    // The sentence is "<command>, <class label> showed no sign of work for ...": the label must be the one the production
    // classification gives that command.
    let (before, found): (&str, ChildClass) = [ChildClass::Plumbing, ChildClass::Object]
        .iter()
        .filter_map(|class| {
            return text
                .find(format!(", {} showed no sign of work for", class.label()).as_str())
                .map(|at| {
                    return (at, *class);
                });
        })
        .min_by_key(|(at, _)| {
            return *at;
        })
        .map(|(at, class)| {
            return (&text[..at], class);
        })
        .expect("the sentence names a class");
    // The command starts at the last "git " that follows a space, a colon or a quote (an earlier path may hold one).
    let start: usize = before
        .match_indices("git ")
        .map(|(at, _)| {
            return at;
        })
        .filter(|at| {
            return *at == 0
                || before[..*at].ends_with(|previous: char| {
                    return " :\"(".contains(previous);
                });
        })
        .last()
        .expect("the stopped command is named");
    let command: &str = &before[start..];
    let words: Vec<OsString> = command
        .split_whitespace()
        .skip(1)
        .map(OsString::from)
        .collect();
    assert_eq!(
        found,
        class_of(words.as_slice()),
        "the class of `{command}`: {text}"
    );
    assert_eq!(
        verify_recovery_with_the_packs_before(
            &fixture,
            repo.as_path(),
            "child-bound",
            text.as_str(),
            run_commit,
            packs_before.as_slice()
        ),
        Ok(())
    );
    remove_settled(&fixture);
}
