//! Replay the captured rented step cases against the Rust port.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const testCase of stepCases) assert.deepEqual(await run(testCase), testCase.expected);
//! ```

use crate::remote_branch_fixture_support as support;

use git_policy_cli_container_tests::guest_options_backend::guest_backend_of;
use git_policy_cli_container_tests::guest_options_backend::kind_word;
use git_policy_cli_container_tests::remote_branch_commands::{
    BranchEnvironment,
    MachineSlot,
    RentedTaskRequest,
};
use git_policy_cli_container_tests::remote_branch_error::RemoteBranchError;
use git_policy_cli_container_tests::remote_branch_pattern::KnownPattern;
use git_policy_cli_container_tests::remote_branch_settings::BranchSettings;
use git_policy_cli_container_tests::remote_branch_step::{
    StepResult,
    run_rented_step,
};
use serde_json::Value;
use std::fs;
use std::path::Path;
use support::remote_branch_scripted_commands::ScriptedCommands;
use support::{
    fixture_cases,
    normalize_value,
    object_of,
    scratch_root,
    strings_of,
    value_of_strings,
};

fn error_object(error: &RemoteBranchError) -> Value {
    return object_of(vec![
        ("name", Value::String(error.name().to_owned())),
        ("message", Value::String(error.message().to_owned())),
    ]);
}

fn step_settings() -> BranchSettings {
    return BranchSettings {
        branch: String::from("fix/topic"),
        letters: String::from("qa"),
        letters_for_tests: String::from("qb"),
        library: vec![String::new()],
        program: vec![String::new()],
        known: vec![KnownPattern::compile("^known::").expect("known pattern")],
        land: vec![String::from("land-topic.json")],
        lints: vec![String::from("check"), String::from("clippy")],
        merge_main: true,
        one_machine: false,
    };
}

fn step_request_of(
    input: &Value,
    temp_root: &Path,
) -> RentedTaskRequest {
    let request: &Value = &input["request"];
    let slot: MachineSlot = match request["slot"].as_str().expect("slot") {
        "r1" => MachineSlot::R1,
        "r2" => MachineSlot::R2,
        other => panic!("unknown slot {other}"),
    };
    return RentedTaskRequest {
        worktree: temp_root.join("worktree").to_string_lossy().into_owned(),
        backend: guest_backend_of(
            git_policy_cli_container_tests::guest_options_backend::GuestBackendKind::Ovh,
        ),
        action: request["action"].as_str().expect("action").to_owned(),
        slot,
        machine: request["machine"].as_str().expect("machine").to_owned(),
        filter_words: strings_of(&request["filterWords"]),
        environment: BranchEnvironment::empty(),
    };
}

#[test]
fn step_cases_match_the_captured_corpus() {
    support::use_utc_timezone();
    for case in fixture_cases() {
        let id: &str = case["id"].as_str().expect("id");
        if case["group"].as_str() != Some("step") {
            continue;
        }
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        let suffix: &str = id.strip_prefix("step/").expect("step id prefix");
        let temp = scratch_root("step-case");
        let log_directory = temp.path().join("step-logs").join(suffix);
        let log_directory_text: String = log_directory.to_string_lossy().into_owned();
        let create_path = temp.path().join("create.log");
        let create_path_text: String = create_path.to_string_lossy().into_owned();
        if let Some(content) = input["createLogText"].as_str() {
            fs::write(create_path.as_path(), content).expect("create log");
        } else if create_path.exists() {
            fs::remove_file(create_path.as_path()).expect("create log removed");
        }
        let commands = ScriptedCommands::new().with_task_answers(&input["answers"]);
        let request: RentedTaskRequest = step_request_of(input, temp.path());
        let settings: BranchSettings = step_settings();
        let printed: std::cell::RefCell<Vec<String>> = std::cell::RefCell::new(Vec::new());
        let print = |line: String| {
            printed.borrow_mut().push(line);
        };
        let clock: std::cell::Cell<i64> = std::cell::Cell::new(0);
        let mut now = || -> i64 {
            clock.set(clock.get() + 1_000);
            return clock.get();
        };
        let sleeps: std::cell::RefCell<Vec<u64>> = std::cell::RefCell::new(Vec::new());
        let mut sleep = |milliseconds: u64| {
            sleeps.borrow_mut().push(milliseconds);
            clock.set(clock.get() + i64::try_from(milliseconds).unwrap_or(0));
        };
        let result = run_rented_step(
            &commands,
            &request,
            &settings,
            create_path_text.as_str(),
            log_directory_text.as_str(),
            &print,
            &mut now,
            &mut sleep,
        );
        let requests: Vec<Value> = commands
            .task_requests
            .borrow()
            .iter()
            .map(|asked| {
                return object_of(vec![
                    ("action", Value::String(asked.action.clone())),
                    ("slot", Value::String(asked.slot.word().to_owned())),
                    ("machine", Value::String(asked.machine.clone())),
                    (
                        "filterWords",
                        value_of_strings(asked.filter_words.as_slice()),
                    ),
                    (
                        "backendKind",
                        Value::String(kind_word(asked.backend.kind).to_owned()),
                    ),
                ]);
            })
            .collect();
        let sleeps_value: Value = Value::Array(
            sleeps
                .borrow()
                .iter()
                .map(|value| return Value::from(*value))
                .collect(),
        );
        let printed_value: Value = value_of_strings(printed.borrow().as_slice());
        let mut log_files: Vec<Value> = Vec::new();
        if let Ok(entries) = fs::read_dir(log_directory.as_path()) {
            let mut names: Vec<String> = entries
                .filter_map(|entry| return entry.ok())
                .map(|entry| return entry.file_name().to_string_lossy().into_owned())
                .collect();
            names.sort();
            for name in names {
                let text: String = fs::read_to_string(log_directory.join(name.as_str()))
                    .expect("step log readable");
                log_files.push(object_of(vec![
                    ("name", Value::String(name)),
                    ("text", Value::String(text)),
                ]));
            }
        }
        let actual: Value = match result {
            Ok(step_result) => {
                let result_value: Value = match step_result {
                    StepResult::Green => {
                        object_of(vec![("kind", Value::String(String::from("green")))])
                    }
                    StepResult::Red(red) => object_of(vec![
                        ("kind", Value::String(String::from("red"))),
                        ("what", Value::String(red.what)),
                        ("words", value_of_strings(red.words.as_slice())),
                    ]),
                };
                object_of(vec![
                    ("ok", Value::Bool(true)),
                    ("result", result_value),
                    ("printed", printed_value),
                    ("requests", Value::Array(requests)),
                    ("sleeps", sleeps_value),
                    ("logFiles", Value::Array(log_files)),
                ])
            }
            Err(error) => object_of(vec![
                ("ok", Value::Bool(false)),
                ("error", error_object(&error)),
                ("printed", printed_value),
                ("requests", Value::Array(requests)),
                ("sleeps", sleeps_value),
            ]),
        };
        assert_eq!(normalize_value(&actual, temp.path()), *expected, "{id}");
    }
}
