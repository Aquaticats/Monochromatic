//! Replays listing,
//! create,
//! destroy and main cases with scripted runners.

use super::support::{
    ScriptedRunner, calls_value, input_string_list, input_text, object_value, ok_value,
    recipe_calls_value, scratch_dir,
};
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackend, guest_backend_of, kind_of,
};
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::release_smoke_running_a_command::CommandOutcome;
use git_policy_cli_container_tests::remote_machine_create::{
    RemoteMachineCreateFailure, make_the_machine_when_none_is_listed,
};
use git_policy_cli_container_tests::remote_machine_destroy::destroy_the_machines_of_the_round;
use git_policy_cli_container_tests::remote_machine_error::RemoteMachineFailure;
use git_policy_cli_container_tests::remote_machine_listing::{
    MachineListing, MachinesOfThePrefixListing, machine_listing,
    machines_of_the_prefix_listed,
};
use git_policy_cli_container_tests::remote_machine_main::{
    RemoteMachineHooks, main as run_main,
};
use git_policy_cli_container_tests::remote_machine_program_runner::RemoteMachineProgramRunner;
use git_policy_cli_container_tests::rented_commit_source::RentedCommitSource;
use serde_json::Value;

struct MissingMvmRunner;

impl RemoteMachineProgramRunner for MissingMvmRunner {
    fn run_command(
        &mut self,
        _program: &str,
        _args: &[String],
        _timeout_milliseconds: i64,
    ) -> CommandOutcome {
        return CommandOutcome {
            status: -1,
            stdout: String::new(),
            stderr: String::new(),
            timed_out: false,
            problem: Some(String::from("spawn mvm ENOENT")),
        };
    }
}

struct RecordingHooks {
    prepare_calls: usize,
    snapshot_calls: usize,
}

impl RecordingHooks {
    fn new() -> Self {
        return Self {
            prepare_calls: 0,
            snapshot_calls: 0,
        };
    }
}

impl RemoteMachineHooks for RecordingHooks {
    fn prepare<R: RemoteMachineProgramRunner>(
        &mut self,
        _runner: &mut R,
        _chosen: &GuestFacts,
        _backend: &GuestBackend,
        _call_token: &str,
        _lock_path: Option<&str>,
        _write: &mut dyn FnMut(&str),
    ) -> Result<(), RemoteMachineFailure> {
        self.prepare_calls += 1;
        return Ok(());
    }

    fn push_worktree_snapshot<R: RemoteMachineProgramRunner>(
        &mut self,
        _runner: &mut R,
        _chosen: &GuestFacts,
        _backend: &GuestBackend,
        _root: &str,
    ) -> Result<(), RemoteMachineFailure> {
        self.snapshot_calls += 1;
        return Ok(());
    }
}

fn backend_of(input: &Value) -> GuestBackend {
    let word: &str = input
        .get("kind")
        .and_then(Value::as_str)
        .unwrap_or("ovh");
    let kind = kind_of(word).unwrap_or_else(|| panic!("known backend kind {word}"));
    return guest_backend_of(kind);
}

fn listing_value(listing: MachineListing) -> Value {
    return match listing {
        MachineListing::Listed => object_value(vec![("kind", Value::String(String::from("listed")))]),
        MachineListing::NotListed => {
            object_value(vec![("kind", Value::String(String::from("not-listed")))])
        }
        MachineListing::Unreadable(unreadable) => object_value(vec![
            ("kind", Value::String(String::from("unreadable"))),
            ("command", Value::String(unreadable.command)),
            ("said", Value::String(unreadable.said)),
        ]),
    };
}

fn prefix_listing_value(listing: MachinesOfThePrefixListing) -> Value {
    return match listing {
        MachinesOfThePrefixListing::Read { names } => {
            let values: Vec<Value> = names.iter().map(|name| return Value::String(name.clone())).collect();
            object_value(vec![
                ("kind", Value::String(String::from("read"))),
                ("names", Value::Array(values)),
            ])
        }
        MachinesOfThePrefixListing::Unreadable(unreadable) => object_value(vec![
            ("kind", Value::String(String::from("unreadable"))),
            ("command", Value::String(unreadable.command)),
            ("said", Value::String(unreadable.said)),
        ]),
    };
}

fn replay_machine_listing(input: &Value, expected: &Value, id: &str) {
    let backend: GuestBackend = backend_of(input);
    let chosen: GuestFacts = GuestFacts {
        name: String::from("zh-r1"),
        log_dir: String::from("/logs"),
    };
    let never_ran: bool = input.get("searchPath").and_then(Value::as_str)
        == Some("/nonexistent-path");
    let value: Value = if never_ran {
        let mut runner: MissingMvmRunner = MissingMvmRunner;
        let listing: MachineListing = machine_listing(&mut runner, &chosen, &backend);
        let listing_v: Value = listing_value(listing);
        let outcome: Value = object_value(vec![
            ("kind", Value::String(String::from("ok"))),
            ("value", listing_v),
        ]);
        object_value(vec![
            ("outcome", outcome),
            ("mvmCalls", Value::Array(Vec::new())),
        ])
    } else {
        let failures: &Value = input.get("failures").unwrap_or(&Value::Null);
        let mut runner: ScriptedRunner = ScriptedRunner::from_input(input, failures);
        let listing: MachineListing = machine_listing(&mut runner, &chosen, &backend);
        let listing_v: Value = listing_value(listing);
        let outcome: Value = object_value(vec![
            ("kind", Value::String(String::from("ok"))),
            ("value", listing_v),
        ]);
        let calls: Value = calls_value(runner.calls.as_slice());
        object_value(vec![("outcome", outcome), ("mvmCalls", calls)])
    };
    assert_eq!(value, *ok_value(expected, id), "case {id}");
}

fn replay_prefix_listing(input: &Value, expected: &Value, id: &str) {
    let backend: GuestBackend = backend_of(input);
    let failures: &Value = input.get("failures").unwrap_or(&Value::Null);
    let mut runner: ScriptedRunner = ScriptedRunner::from_input(input, failures);
    let listing: MachinesOfThePrefixListing =
        machines_of_the_prefix_listed(&mut runner, "zh-", &backend);
    let calls: Value = calls_value(runner.calls.as_slice());
    let actual: Value = object_value(vec![
        ("outcome", prefix_listing_value(listing)),
        ("mvmCalls", calls),
    ]);
    assert_eq!(actual, *ok_value(expected, id), "case {id}");
}

fn create_outcome(result: Result<bool, RemoteMachineCreateFailure>) -> Value {
    return match result {
        Ok(made) => object_value(vec![
            ("kind", Value::String(String::from("ok"))),
            ("value", object_value(vec![("made", Value::Bool(made))])),
        ]),
        Err(failure) => object_value(vec![
            ("kind", Value::String(String::from("error"))),
            ("name", Value::String(failure.name().to_owned())),
            ("message", Value::String(failure.message().to_owned())),
        ]),
    };
}

fn replay_create(input: &Value, expected: &Value, id: &str) {
    let backend: GuestBackend = backend_of(input);
    let scratch = scratch_dir("create");
    let chosen: GuestFacts = GuestFacts {
        name: input_text(input, "callName").to_owned(),
        log_dir: scratch.path().to_string_lossy().into_owned(),
    };
    let failures: &Value = input.get("failures").unwrap_or(&Value::Null);
    let mut runner: ScriptedRunner = ScriptedRunner::from_input(input, failures);
    let mut report = |_line: &str| {};
    let result = make_the_machine_when_none_is_listed(
        &mut runner,
        &chosen,
        &backend,
        None,
        &mut report,
    );
    let outcome: Value = create_outcome(result);
    let actual: Value = object_value(vec![
        ("outcome", outcome),
        ("mvmCalls", calls_value(runner.calls.as_slice())),
        ("recipeCalls", recipe_calls_value(runner.recipe_calls.as_slice())),
    ]);
    assert_eq!(actual, *ok_value(expected, id), "case {id}");
}

fn replay_destroy(input: &Value, expected: &Value, id: &str) {
    let backend: GuestBackend = backend_of(input);
    let scratch = scratch_dir("destroy");
    let chosen: GuestFacts = GuestFacts {
        name: input_text(input, "callName").to_owned(),
        log_dir: scratch.path().to_string_lossy().into_owned(),
    };
    let failures: &Value = input.get("failures").unwrap_or(&Value::Null);
    let mut runner: ScriptedRunner = ScriptedRunner::from_input(input, failures);
    let mut report = |_line: &str| {};
    let result = destroy_the_machines_of_the_round(&mut runner, &chosen, &backend, &mut report);
    let outcome: Value = match result {
        Ok(status) => object_value(vec![
            ("kind", Value::String(String::from("ok"))),
            ("value", object_value(vec![("status", Value::from(status))])),
        ]),
        Err(error) => object_value(vec![
            ("kind", Value::String(String::from("error"))),
            ("name", Value::String(error.name().to_owned())),
            ("message", Value::String(error.message().to_owned())),
        ]),
    };
    let actual: Value = object_value(vec![
        ("outcome", outcome),
        ("mvmCalls", calls_value(runner.calls.as_slice())),
        ("recipeCalls", recipe_calls_value(runner.recipe_calls.as_slice())),
    ]);
    assert_eq!(actual, *ok_value(expected, id), "case {id}");
}

fn replay_main(input: &Value, expected: &Value, id: &str) {
    let argv: Vec<String> = input_string_list(input, "argv");
    let failures: &Value = input.get("failures").unwrap_or(&Value::Null);
    let mut runner: ScriptedRunner = ScriptedRunner::from_input(input, failures);
    let mut hooks: RecordingHooks = RecordingHooks::new();
    let scratch = scratch_dir("main");
    let log_dir: String = scratch.path().to_string_lossy().into_owned();
    let source = RentedCommitSource::Push {
        reason: String::from("this fixture names its own commit source"),
    };
    let mut report = |_line: &str| {};
    let mut write = |_text: &str| {};
    let result = run_main(
        &mut runner,
        &mut hooks,
        argv.as_slice(),
        "/work",
        Some(log_dir.as_str()),
        Some("9f2c1d0e5b7a4c3f8d6e1a2b3c4d5e6f"),
        Some(source),
        &mut report,
        &mut write,
    );
    assert_eq!(hooks.prepare_calls, 0, "case {id}: prepare not reached");
    assert_eq!(hooks.snapshot_calls, 0, "case {id}: snapshot not reached");
    let outcome: Value = match result {
        Ok(status) => object_value(vec![
            ("kind", Value::String(String::from("ok"))),
            ("value", object_value(vec![("status", Value::from(status))])),
        ]),
        Err(failure) => object_value(vec![
            ("kind", Value::String(String::from("error"))),
            ("name", Value::String(failure.name().to_owned())),
            ("message", Value::String(failure.message().to_owned())),
        ]),
    };
    let expected_value: &Value = ok_value(expected, id);
    assert_eq!(outcome, expected_value["outcome"], "case {id}");
    assert_eq!(calls_value(runner.calls.as_slice()), expected_value["mvmCalls"], "case {id}");
    assert_eq!(
        recipe_calls_value(runner.recipe_calls.as_slice()),
        expected_value["recipeCalls"],
        "case {id}"
    );
    let actual: Value = object_value(vec![
        ("outcome", outcome),
        ("mvmCalls", calls_value(runner.calls.as_slice())),
        ("recipeCalls", recipe_calls_value(runner.recipe_calls.as_slice())),
    ]);
    assert_eq!(actual, *expected_value, "case {id}");
}

pub fn replay(operation: &str, input: &Value, expected: &Value, id: &str) -> bool {
    match operation {
        "machineListing" => replay_machine_listing(input, expected, id),
        "machinesOfThePrefixListed" => replay_prefix_listing(input, expected, id),
        "makeTheMachineWhenNoneIsListed" => replay_create(input, expected, id),
        "destroyTheMachinesOfTheRound" => replay_destroy(input, expected, id),
        "main" => replay_main(input, expected, id),
        _ => return false,
    }
    return true;
}
