//! Wait lifecycle,
//! detached start,
//! step log and interrupt watch controls.

use super::support::{
    ScriptedRunner,
    object_value,
    scratch_dir,
};
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackendKind,
    guest_backend_of,
};
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::guest_script_step_ending::GuestStepCommandRequest;
use git_policy_cli_container_tests::remote_machine_interrupt_notice::{
    INTERRUPT_SIGNALS,
    InterruptSignalRegistrar,
    InterruptWatch,
};
use git_policy_cli_container_tests::remote_machine_log_follow::{
    FOLLOW_INTERVAL_MS,
    PageRead,
    UNREADABLE_LOG_BOUND_MS,
    follow_guest_log_with,
};
use git_policy_cli_container_tests::remote_machine_log_names::call_token_of;
use git_policy_cli_container_tests::remote_machine_program_runner::run_step_command_with_runner;
use git_policy_cli_container_tests::remote_machine_steps::run_in_the_machine;
use serde_json::Value;
use std::collections::VecDeque;
use std::fs;
use std::os::unix::fs::PermissionsExt;

fn scripted_input(answers: Vec<(&str, Value)>) -> Value {
    return object_value(vec![("answers", object_value(answers))]);
}

fn exec_answer(
    status: i64,
    stdout: &str,
    stderr: &str,
    timed_out: bool,
) -> Value {
    return object_value(vec![
        ("status", Value::from(status)),
        ("stdout", Value::String(stdout.to_owned())),
        ("stderr", Value::String(stderr.to_owned())),
        ("timedOut", Value::Bool(timed_out)),
    ]);
}

#[test]
fn follow_wait_uses_the_interval_between_pages() {
    let mut pages: VecDeque<String> = VecDeque::new();
    pages.push_back(String::from("one\n"));
    pages.push_back(String::from("two\nDONE=0\n"));
    let mut asked: Vec<u64> = Vec::new();
    let mut waits: Vec<i64> = Vec::new();
    let mut printed: String = String::new();
    let mut read_page = |from_line: u64| -> PageRead {
        asked.push(from_line);
        return PageRead::of_text(pages.pop_front().unwrap_or_default());
    };
    let mut write = |text: &str| {
        printed.push_str(text);
    };
    let mut now = || -> i64 {
        return 0;
    };
    let mut wait = |milliseconds: i64| {
        waits.push(milliseconds);
    };
    let status = follow_guest_log_with(
        "mvm-zh-r1",
        "log.txt",
        5_000,
        &mut write,
        false,
        &mut read_page,
        &mut now,
        &mut wait,
    )
    .expect("log ends with status");
    assert_eq!(status, 0);
    assert_eq!(asked, vec![1, 2]);
    assert_eq!(waits, vec![FOLLOW_INTERVAL_MS]);
    assert_eq!(printed, "one\ntwo\n");
}

#[test]
fn follow_wait_refuses_after_the_deadline_passes() {
    let mut asked: Vec<u64> = Vec::new();
    let mut waits: Vec<i64> = Vec::new();
    let clock = std::cell::Cell::new(0_i64);
    let mut read_page = |from_line: u64| -> PageRead {
        asked.push(from_line);
        return PageRead::of_text(String::new());
    };
    let mut write = |_text: &str| {};
    let mut now = || -> i64 {
        return clock.get();
    };
    let mut wait = |milliseconds: i64| {
        waits.push(milliseconds);
        clock.set(clock.get() + milliseconds);
    };
    let error = follow_guest_log_with(
        "mvm-zh-r1",
        "log.txt",
        FOLLOW_INTERVAL_MS,
        &mut write,
        false,
        &mut read_page,
        &mut now,
        &mut wait,
    )
    .expect_err("bound expires without a status line");
    assert_eq!(asked, vec![1]);
    assert_eq!(waits, vec![FOLLOW_INTERVAL_MS]);
    assert_eq!(
        error.message(),
        "log.txt: the action wrote no status line inside the bound this call gave it, so this call stopped following it and the machine keeps it; read log.txt in the machine's shared folder, or delete the machine"
    );
}

/// Follow a log whose reads answer by the clock,
/// under a bound far beyond the one for reads that fail.
fn follow_by_the_clock(answer: &dyn Fn(i64) -> PageRead) -> (Result<i32, String>, i64) {
    let clock = std::cell::Cell::new(0_i64);
    let mut read_page = |_from_line: u64| -> PageRead {
        return answer(clock.get());
    };
    let mut write = |_text: &str| {};
    let mut now = || -> i64 {
        return clock.get();
    };
    let mut wait = |milliseconds: i64| {
        clock.set(clock.get() + milliseconds);
    };
    let result = follow_guest_log_with(
        "mvm-zh-r1",
        "log.txt",
        UNREADABLE_LOG_BOUND_MS * 10,
        &mut write,
        false,
        &mut read_page,
        &mut now,
        &mut wait,
    )
    .map_err(|error| return error.message().to_owned());
    return (result, clock.get());
}

/// A read whose connection dropped.
fn failed_read() -> PageRead {
    return PageRead {
        text: String::new(),
        failure: Some(String::from(
            "ssh: connect to host 10.0.0.1 port 22: Connection reset",
        )),
        missing_machine_words: None,
    };
}

/// A read whose `mvm` says the machine is gone.
fn missing_machine_read() -> PageRead {
    let words: String = String::from(
        "mvm: no Google Cloud machine is named mvm-zh-r1 in the selected zones (us-central1-a)",
    );
    return PageRead {
        text: String::new(),
        failure: Some(words.clone()),
        missing_machine_words: Some(words),
    };
}

#[test]
fn follow_gives_up_a_machine_no_read_reaches() {
    let (result, ended_at) = follow_by_the_clock(&|_at| return failed_read());
    let said: String = result.expect_err("a machine no read reaches ends the call");
    assert_eq!(ended_at, UNREADABLE_LOG_BOUND_MS);
    assert!(said.contains("no read of it got through"), "{said}");
}

#[test]
fn follow_ends_at_the_second_missing_machine_look_with_one_sentence() {
    let (result, ended_at) = follow_by_the_clock(&|_at| return missing_machine_read());
    let said: String = result.expect_err("a machine mvm says is gone ends the call");
    assert_eq!(ended_at, 0, "the wait does not reach its unreadable bound");
    assert!(said.contains("mvm-zh-r1"), "{said}");
    assert!(said.contains("log.txt"), "{said}");
    assert!(said.contains("since 1970-01-01 00:00:00 UTC"), "{said}");
    assert!(
        said.contains("provider probably took the machine back"),
        "{said}"
    );
    assert!(
        said.contains("starting the run again is the way on"),
        "{said}"
    );
}

#[test]
fn follow_waits_for_a_network_that_comes_back() {
    let back_at: i64 = UNREADABLE_LOG_BOUND_MS - FOLLOW_INTERVAL_MS;
    let fails_again_until: i64 = back_at + UNREADABLE_LOG_BOUND_MS;
    let (result, ended_at) = follow_by_the_clock(&|at| {
        if at == back_at {
            return PageRead::of_text(String::new());
        }
        if at >= fails_again_until {
            return PageRead::of_text(String::from("DONE=0\n"));
        }
        return failed_read();
    });
    assert_eq!(result, Ok(0));
    assert_eq!(ended_at, fails_again_until);
}

#[test]
fn detached_start_pushes_both_scripts_and_stops_asking_after_done() {
    let scratch = scratch_dir("detached-start");
    let log_dir = scratch.path().join("logs");
    fs::create_dir_all(&log_dir).expect("host log folder");
    let backend = guest_backend_of(GuestBackendKind::Libvirt);
    let chosen = GuestFacts {
        name: String::from("zh-r1"),
        log_dir: log_dir.to_string_lossy().into_owned(),
    };
    let input = scripted_input(vec![(
        "exec",
        Value::Array(vec![
            exec_answer(0, "", "", false),
            exec_answer(0, "DONE=0\n", "", false),
        ]),
    )]);
    let mut runner = ScriptedRunner::from_input(&input, &Value::Null);
    let log = "rented-action-check-9f2c.log";
    let mut printed: String = String::new();
    let mut write = |text: &str| {
        printed.push_str(text);
    };
    let status = run_in_the_machine(
        &mut runner,
        &chosen,
        "echo hello",
        log,
        70_000,
        &backend,
        false,
        &mut write,
    )
    .expect("detached script ends zero");
    assert_eq!(status, 0);
    assert_eq!(printed, "");
    let verbs: Vec<&str> = runner
        .calls
        .iter()
        .map(|call| return call.verb.as_str())
        .collect();
    assert_eq!(verbs, vec!["push", "push", "exec", "exec"]);
    let tail_args: String = runner.calls[3].args.join(" ");
    assert!(tail_args.contains(&format!("tail --lines=+1 '/mnt/shared/{log}'")));
    for suffix in ["step.sh", "launch.sh"] {
        let path = log_dir.join(format!("{log}.{suffix}"));
        let metadata = fs::metadata(path.as_path()).expect("script file exists");
        assert_eq!(metadata.permissions().mode() & 0o777, 0o600);
        assert!(
            !fs::read_to_string(path.as_path())
                .expect("script text")
                .is_empty()
        );
    }
}

#[test]
fn step_command_runner_writes_the_log_and_refuses_a_stopped_command() {
    let scratch = scratch_dir("step-command");
    let log_dir = scratch.path().to_string_lossy().into_owned();
    let input = scripted_input(vec![(
        "list",
        Value::Array(vec![exec_answer(-1, "partial", "stopped", true)]),
    )]);
    let mut runner = ScriptedRunner::from_input(&input, &Value::Null);
    let request = GuestStepCommandRequest {
        log_directory: log_dir.clone(),
        program: String::from("mvm"),
        argument_words: vec![String::from("list")],
        log: String::from("step.log"),
        timeout_milliseconds: 50,
    };
    let error =
        run_step_command_with_runner(&mut runner, &request).expect_err("stopped command refuses");
    assert!(error.message().contains("was still running after 50 ms"));
    let written: String =
        fs::read_to_string(scratch.path().join("step.log")).expect("step log is written");
    assert_eq!(written, "partialstopped");
}

#[derive(Default)]
struct FakeRegistrar {
    registered: Vec<String>,
    unregistered: Vec<String>,
}

impl InterruptSignalRegistrar for FakeRegistrar {
    fn register(
        &mut self,
        signal: &str,
    ) {
        self.registered.push(signal.to_owned());
    }

    fn unregister(
        &mut self,
        signal: &str,
    ) {
        self.unregistered.push(signal.to_owned());
    }
}

#[test]
fn interrupt_watch_installs_and_removes_every_signal_once() {
    let mut registrar = FakeRegistrar::default();
    {
        let mut watch = InterruptWatch::install(&mut registrar);
        watch.dispose();
        watch.dispose();
    }
    assert_eq!(registrar.registered.len(), INTERRUPT_SIGNALS.len());
    assert_eq!(registrar.unregistered.len(), INTERRUPT_SIGNALS.len());
    for (expected, actual) in INTERRUPT_SIGNALS.iter().zip(registrar.unregistered.iter()) {
        assert_eq!(expected, actual);
    }
}

/// What:
///  Checks the generated call token uses only lowercase hexadecimal digits.
/// Why:
///  the token becomes a log file name and matches the TypeScript hex word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const character of callTokenOf()) expect('0123456789abcdef').toContain(character);
/// ```
#[test]
fn call_token_uses_only_lowercase_hexadecimal_digits() {
    // `token` is one freshly generated call token.
    let token: String = call_token_of();
    assert!(!token.is_empty());
    assert!(
        token
            .chars()
            .all(|character| return "0123456789abcdef".contains(character)),
        "token {token:?}"
    );
}

/// What:
///  Runs two calls against one machine folder and checks each answer stays its own.
/// Why:
///  two actions of one machine share the log folder,
///  so their log names must keep their lines and statuses apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [clippy, test] = await Promise.all([callFor(clippyLog), callFor(testLog)]);
/// expect(clippy.stdout).toBe(CLIPPY_TEXT);
/// expect(test.stdout).toBe(TEST_TEXT);
/// ```
#[test]
fn two_calls_of_one_machine_folder_keep_their_lines_and_statuses_apart() {
    // `scratch` holds the one host log folder both calls write their scripts into.
    let scratch = scratch_dir("two-calls-one-folder");
    // `log_dir` is the shared host log folder.
    let log_dir = scratch.path().join("logs");
    fs::create_dir_all(&log_dir).expect("host log folder");
    // `log_dir_text` is the folder's owned path text for both chosen records.
    let log_dir_text: String = log_dir.to_string_lossy().into_owned();
    // `backend` is the libvirt backend both calls drive.
    let backend = guest_backend_of(GuestBackendKind::Libvirt);
    // `clippy_log` and `test_log` name the two different action logs.
    let clippy_log = "rented-action-clippy-call-a.log";
    let test_log = "rented-action-test-call-b.log";
    // `clippy_input` holds the clippy call's scripted answers ending zero.
    let clippy_input = scripted_input(vec![(
        "exec",
        Value::Array(vec![
            exec_answer(0, "", "", false),
            exec_answer(0, "clippy line\nDONE=0\n", "", false),
        ]),
    )]);
    // `test_input` holds the test call's scripted answers ending two.
    let test_input = scripted_input(vec![(
        "exec",
        Value::Array(vec![
            exec_answer(0, "", "", false),
            exec_answer(0, "test line\nDONE=2\n", "", false),
        ]),
    )]);
    // `results` holds each call's returned status and printed text.
    let results: Vec<(i32, String)> = std::thread::scope(|scope| {
        // `clippy_handle` runs the clippy call in its own thread.
        let clippy_handle = scope.spawn(|| {
            let mut runner = ScriptedRunner::from_input(&clippy_input, &Value::Null);
            let chosen = GuestFacts {
                name: String::from("zh-r1"),
                log_dir: log_dir_text.clone(),
            };
            let mut printed = String::new();
            let mut write = |text: &str| {
                printed.push_str(text);
            };
            let status = run_in_the_machine(
                &mut runner,
                &chosen,
                "echo clippy",
                clippy_log,
                70_000,
                &backend,
                false,
                &mut write,
            )
            .expect("clippy call ends");
            return (status, printed);
        });
        // `test_handle` runs the test call in its own thread.
        let test_handle = scope.spawn(|| {
            let mut runner = ScriptedRunner::from_input(&test_input, &Value::Null);
            let chosen = GuestFacts {
                name: String::from("zh-r1"),
                log_dir: log_dir_text.clone(),
            };
            let mut printed = String::new();
            let mut write = |text: &str| {
                printed.push_str(text);
            };
            let status = run_in_the_machine(
                &mut runner,
                &chosen,
                "echo test",
                test_log,
                70_000,
                &backend,
                false,
                &mut write,
            )
            .expect("test call ends");
            return (status, printed);
        });
        return vec![
            clippy_handle.join().expect("clippy thread completes"),
            test_handle.join().expect("test thread completes"),
        ];
    });
    assert_eq!(results[0], (0, String::from("clippy line\n")));
    assert_eq!(results[1], (2, String::from("test line\n")));
}

/// What:
///  Leaves another call's finished log beside this call's and checks it is ignored unchanged.
/// Why:
///  a follower that read every log in the folder would answer the neighbour's status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFile(otherCallLog, OTHER_CALL_TEXT);
/// const answered = await callFor(thisCallLog);
/// expect(answered.stdout).toBe(THIS_CALL_TEXT);
/// expect(await readFile(otherCallLog, 'utf8')).toBe(OTHER_CALL_TEXT);
/// ```
#[test]
fn another_calls_finished_log_beside_this_one_is_ignored_and_left_unchanged() {
    // `scratch` holds the shared host log folder.
    let scratch = scratch_dir("neighbour-log");
    // `log_dir` is the shared host log folder.
    let log_dir = scratch.path().join("logs");
    fs::create_dir_all(&log_dir).expect("host log folder");
    // `other_text` is the finished neighbour log's whole text.
    let other_text: &str = "the other call said this\nDONE=0\n";
    // `other_path` is the neighbour's log name inside the shared folder.
    let other_path = log_dir.join("rented-action-clippy-neighbour.log");
    fs::write(other_path.as_path(), other_text).expect("neighbour log writes");
    // `backend` is the libvirt backend this call drives.
    let backend = guest_backend_of(GuestBackendKind::Libvirt);
    // `chosen` names the machine and the shared host log folder.
    let chosen = GuestFacts {
        name: String::from("zh-r1"),
        log_dir: log_dir.to_string_lossy().into_owned(),
    };
    // `input` holds this call's scripted answers ending one.
    let input = scripted_input(vec![(
        "exec",
        Value::Array(vec![
            exec_answer(0, "", "", false),
            exec_answer(0, "this call said this\nDONE=1\n", "", false),
        ]),
    )]);
    // `runner` replays this call's answers.
    let mut runner = ScriptedRunner::from_input(&input, &Value::Null);
    // `printed` collects this call's printed text.
    let mut printed: String = String::new();
    // `write` appends one printed chunk.
    let mut write = |text: &str| {
        printed.push_str(text);
    };
    // `status` is this call's returned status.
    let status = run_in_the_machine(
        &mut runner,
        &chosen,
        "echo this call",
        "rented-action-clippy-this-call.log",
        70_000,
        &backend,
        false,
        &mut write,
    )
    .expect("call ends");
    assert_eq!(status, 1);
    assert_eq!(printed, "this call said this\n");
    let neighbour: String = fs::read_to_string(other_path.as_path()).expect("neighbour log reads");
    assert_eq!(neighbour, other_text);
}
