//! Replay of the run fixture group against inert recording backends.

use std::fs;
use std::path::PathBuf;

use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackend,
    GuestBackendKind,
    guest_backend_of,
    kind_of,
};
use git_policy_cli_container_tests::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::guest_script_host_paths::basename_posix;
use git_policy_cli_container_tests::remote_verdict_error::RemoteVerdictError;
use git_policy_cli_container_tests::remote_verdict_run::{
    GATE_PREPARE_LOG,
    prepare_the_gate,
    read_machine_file,
    run_the_checks,
    run_the_gate,
};
use git_policy_cli_container_tests::remote_verdict_script_constants::{
    CHECKS_ACTION_TIMEOUT_MS,
    GATE_ACTION_TIMEOUT_MS,
    GATE_PREPARE_TIMEOUT_MS,
    GATE_SNAPSHOT_ARCHIVE,
};
use serde_json::Value;

use crate::remote_verdict_support::{
    FakeMachine,
    object_value,
    scratch_dir,
    strings,
};

fn text(value: &Value, key: &str) -> String {
    return value[key].as_str().expect("string field").to_string();
}

fn backend_from_input(input: &Value) -> GuestBackend {
    let name: String = text(input, "backendKind");
    let kind: GuestBackendKind = kind_of(name.as_str()).expect("known backend kind");
    return guest_backend_of(kind);
}

fn normalized_args(
    args: &[String],
    log_dir: &str,
    copy_token: &str,
) -> Vec<Value> {
    let pulled_prefix: String = format!("pulled-{copy_token}-");
    let mut output: Vec<Value> = Vec::new();
    for argument in args {
        let normalized: String = argument
            .replace(log_dir, "<logDir>")
            .replace(pulled_prefix.as_str(), "pulled-<uuid>-");
        output.push(Value::String(normalized));
    }
    return output;
}

fn replay_read_machine_file(input: &Value, expected: &Value) {
    let scratch = scratch_dir("read-machine-file");
    let log_dir: PathBuf = scratch.path().join("logs");
    fs::create_dir_all(&log_dir).expect("log folder is made");
    let log_dir_text: String = log_dir.to_string_lossy().into_owned();
    let path: String = text(input, "path");
    let basename: String = basename_posix(path.as_str());
    let mut machine = FakeMachine::default();
    if expected.get("refused").and_then(Value::as_bool) == Some(true) {
        machine
            .pull_files
            .insert(basename, String::from("ignored\n"));
        machine.pull_write_copy = false;
    } else {
        let value: String = expected["value"].as_str().expect("value text").to_string();
        if !value.is_empty() {
            machine.pull_files.insert(basename, value);
        }
    }
    let chosen = GuestFacts {
        name: text(&input["chosen"], "name"),
        log_dir: log_dir_text.clone(),
    };
    let backend: GuestBackend = backend_from_input(input);
    let result = read_machine_file(&machine, &chosen, path.as_str(), &backend);
    if expected.get("refused").and_then(Value::as_bool) == Some(true) {
        let error: RemoteVerdictError = result.expect_err("read refuses");
        assert_eq!(expected["errorName"].as_str(), Some(error.name()));
    } else {
        assert_eq!(
            result.expect("read succeeds"),
            expected["value"].as_str().expect("expected value")
        );
    }
    let calls = machine.calls.borrow();
    assert_eq!(calls.host_commands.len(), 1);
    let request = &calls.host_commands[0];
    assert_eq!(request.command, "mvm");
    assert_eq!(request.timeout_milliseconds, HOST_COMMAND_TIMEOUT_MS);
    let mut actual_calls: Vec<Value> = Vec::new();
    for command in &calls.host_commands {
        actual_calls.push(object_value(vec![
            ("verb", Value::String(String::from("pull"))),
            (
                "args",
                Value::Array(normalized_args(
                    command.args.as_slice(),
                    log_dir_text.as_str(),
                    machine.copy_token.as_str(),
                )),
            ),
        ]));
    }
    assert_eq!(Value::Array(actual_calls), expected["calls"]);
    let mut leftovers: Vec<String> = Vec::new();
    for entry in fs::read_dir(&log_dir).expect("log folder reads") {
        leftovers.push(
            entry
                .expect("entry reads")
                .file_name()
                .to_string_lossy()
                .into_owned(),
        );
    }
    leftovers.sort();
    assert_eq!(leftovers, strings(&expected["leftoverFiles"]));
}

fn replay_run_script(
    input: &Value,
    expected: &Value,
    operation: &str,
) {
    let scratch = scratch_dir("run-script");
    let log_dir: PathBuf = scratch.path().join("logs");
    fs::create_dir_all(&log_dir).expect("log folder is made");
    let chosen = GuestFacts {
        name: text(&input["chosen"], "name"),
        log_dir: log_dir.to_string_lossy().into_owned(),
    };
    let backend: GuestBackend = backend_from_input(input);
    let deadline: f64 = input["checksDeadlineSeconds"]
        .as_f64()
        .expect("deadline");
    let token: String = text(input, "callToken");
    let wanted_status: i32 = expected["value"].as_i64().expect("status") as i32;
    let machine = FakeMachine::default();
    machine
        .run_statuses
        .borrow_mut()
        .push_back(wanted_status);
    let status: i32 = if operation == "runTheGate" {
        run_the_gate(
            &machine,
            &chosen,
            deadline,
            &backend,
            Some(token.as_str()),
            None,
            None,
        )
        .expect("gate run returns")
    } else {
        run_the_checks(
            &machine,
            &chosen,
            deadline,
            &backend,
            Some(token.as_str()),
            None,
        )
        .expect("checks run returns")
    };
    assert_eq!(i64::from(status), expected["value"].as_i64().expect("value"));
    let calls = machine.calls.borrow();
    assert_eq!(calls.scripts.len(), 1);
    let script_call = &calls.scripts[0];
    if operation == "runTheGate" {
        assert_eq!(script_call.kind, "gate");
    } else {
        assert_eq!(script_call.kind, "checks");
    }
    assert_eq!(
        script_call.archive_path,
        format!(
            "{}/{}",
            backend.guest_shared_folder, GATE_SNAPSHOT_ARCHIVE
        )
    );
    assert_eq!(script_call.checks_deadline_seconds, deadline);
    assert!(script_call.fetched_commit.is_none());
    assert_eq!(calls.runs.len(), 1);
    let run = &calls.runs[0];
    let log_name: String = format!("rented-gate-stream-{token}.log");
    assert_eq!(run.log, log_name);
    let expected_timeout: i64 = if operation == "runTheGate" {
        GATE_ACTION_TIMEOUT_MS
    } else {
        CHECKS_ACTION_TIMEOUT_MS
    };
    assert_eq!(run.timeout_milliseconds, expected_timeout);
    assert_eq!(run.chosen, chosen);
    assert_eq!(run.backend.kind, backend.kind);
    if operation == "runTheGate" {
        assert_eq!(run.script, machine.gate_script_text);
    } else {
        assert_eq!(run.script, machine.checks_script_text);
    }
    let expected_calls: String = expected["calls"].to_string();
    assert!(
        expected_calls.contains(format!("rented-gate-stream-{token}.log").as_str()),
        "captured calls name the stream log"
    );
    let step_files: Vec<String> = strings(&expected["stepFiles"]);
    assert!(step_files.contains(&format!("{log_name}.step.sh")));
    assert!(step_files.contains(&format!("{log_name}.launch.sh")));
}

fn replay_prepare_gate(input: &Value, expected: &Value) {
    let scratch = scratch_dir("prepare-gate");
    let log_dir: PathBuf = scratch.path().join("logs");
    fs::create_dir_all(&log_dir).expect("log folder is made");
    let chosen = GuestFacts {
        name: text(&input["chosen"], "name"),
        log_dir: log_dir.to_string_lossy().into_owned(),
    };
    let backend: GuestBackend = backend_from_input(input);
    let machine = FakeMachine {
        prep_script_text: String::from("fixture-preparation-script"),
        ..Default::default()
    };
    machine.run_statuses.borrow_mut().push_back(1);
    let result = prepare_the_gate(&machine, &chosen, &backend);
    assert_eq!(expected["refused"].as_bool(), Some(true));
    let error: RemoteVerdictError = result.expect_err("preparation refuses");
    assert_eq!(expected["errorName"].as_str(), Some(error.name()));
    assert_eq!(
        expected["errorMessage"].as_str(),
        Some(error.message())
    );
    let calls = machine.calls.borrow();
    assert_eq!(calls.runs.len(), 1);
    let run = &calls.runs[0];
    assert_eq!(run.log, GATE_PREPARE_LOG);
    assert_eq!(run.timeout_milliseconds, GATE_PREPARE_TIMEOUT_MS);
    assert_eq!(run.script, "fixture-preparation-script");
    let expected_calls: String = expected["calls"].to_string();
    assert!(expected_calls.contains("rented-gate-prepare.log.step.sh"));
    let step_files: Vec<String> = strings(&expected["stepFiles"]);
    assert!(step_files.contains(&String::from("rented-gate-prepare.log.step.sh")));
    assert!(step_files.contains(&String::from("rented-gate-prepare.log.launch.sh")));
}

/// Replay one run case,
/// answering whether it was handled.
pub fn replay(
    group: &str,
    operation: &str,
    input: &Value,
    expected: &Value,
) -> bool {
    if group != "run" {
        return false;
    }
    match operation {
        "readMachineFile" => replay_read_machine_file(input, expected),
        "runTheGate" | "runTheChecks" => replay_run_script(input, expected, operation),
        "prepareTheGate" => replay_prepare_gate(input, expected),
        _other => panic!("unknown run operation {operation}"),
    }
    return true;
}
