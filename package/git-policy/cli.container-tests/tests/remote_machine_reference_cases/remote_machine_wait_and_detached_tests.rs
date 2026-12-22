//! Wait lifecycle,
//! detached start,
//! step log and interrupt watch controls.

use super::support::{ScriptedRunner, object_value, scratch_dir};
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackendKind, guest_backend_of,
};
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::guest_script_step_ending::GuestStepCommandRequest;
use git_policy_cli_container_tests::remote_machine_interrupt_notice::{
    INTERRUPT_SIGNALS, InterruptSignalRegistrar, InterruptWatch,
};
use git_policy_cli_container_tests::remote_machine_log_follow::{
    FOLLOW_INTERVAL_MS, PageRead, UNREADABLE_LOG_BOUND_MS, follow_guest_log_with,
};
use git_policy_cli_container_tests::remote_machine_program_runner::run_step_command_with_runner;
use git_policy_cli_container_tests::remote_machine_steps::run_in_the_machine;
use serde_json::Value;
use std::collections::VecDeque;
use std::fs;
use std::os::unix::fs::PermissionsExt;

fn scripted_input(answers: Vec<(&str, Value)>) -> Value {
    return object_value(vec![("answers", object_value(answers))]);
}

fn exec_answer(status: i64, stdout: &str, stderr: &str, timed_out: bool) -> Value {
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
fn follow_by_the_clock(
    answer: &dyn Fn(i64) -> PageRead,
) -> (Result<i32, String>, i64) {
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

/// A read `mvm` could not make.
fn failed_read() -> PageRead {
    return PageRead {
        text: String::new(),
        failure: Some(String::from("no Google Cloud machine is named mvm-zh-r1")),
    };
}

#[test]
fn follow_gives_up_a_machine_no_read_reaches() {
    let (result, ended_at) = follow_by_the_clock(&|_at| return failed_read());
    let said: String = result.expect_err("a machine that is gone ends the call");
    assert_eq!(ended_at, UNREADABLE_LOG_BOUND_MS);
    assert!(
        said.contains("no Google Cloud machine is named mvm-zh-r1"),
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
    let verbs: Vec<&str> = runner.calls.iter().map(|call| return call.verb.as_str()).collect();
    assert_eq!(verbs, vec!["push", "push", "exec", "exec"]);
    let tail_args: String = runner.calls[3].args.join(" ");
    assert!(tail_args.contains(&format!("tail --lines=+1 '/mnt/shared/{log}'")));
    for suffix in ["step.sh", "launch.sh"] {
        let path = log_dir.join(format!("{log}.{suffix}"));
        let metadata = fs::metadata(path.as_path()).expect("script file exists");
        assert_eq!(metadata.permissions().mode() & 0o777, 0o600);
        assert!(!fs::read_to_string(path.as_path()).expect("script text").is_empty());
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
    let error = run_step_command_with_runner(&mut runner, &request)
        .expect_err("stopped command refuses");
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
    fn register(&mut self, signal: &str) {
        self.registered.push(signal.to_owned());
    }

    fn unregister(&mut self, signal: &str) {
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
    for (expected, actual) in INTERRUPT_SIGNALS
        .iter()
        .zip(registrar.unregistered.iter())
    {
        assert_eq!(expected, actual);
    }
}
