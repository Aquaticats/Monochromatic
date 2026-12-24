//! Replay the captured end-to-end branch check cases against the Rust port.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const testCase of mainCases) assert.deepEqual(await replay(testCase), testCase.expected);
//! ```

use crate::remote_branch_fixture_support as support;

use git_policy_cli_container_tests::remote_branch::{
    BranchRunOptions,
    main as run_branch_check,
    sleep_milliseconds,
};
use git_policy_cli_container_tests::remote_branch_commands::{
    PlainRemoteBranchCommands,
    RemoteBranchCommands,
};
use git_policy_cli_container_tests::remote_branch_error::RemoteBranchError;
use git_policy_cli_container_tests::remote_branch_worktree::worktree_blocks_of;
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use support::remote_branch_main_harness::{
    MainCommands,
    create_repository,
    git_run,
    isolated_environment,
};
use support::{
    fixture_cases,
    materialize_placeholders,
    normalize_value,
    object_of,
    scratch_root,
    value_of_strings,
};

fn error_of(error: &RemoteBranchError) -> Value {
    return object_of(vec![
        ("name", Value::String(error.name().to_owned())),
        ("message", Value::String(error.message().to_owned())),
    ]);
}

fn land_name_of(settings: &Value) -> String {
    return match &settings["land"] {
        Value::String(name) => name.clone(),
        Value::Array(entries) => entries
            .first()
            .and_then(|entry| return entry.as_str())
            .unwrap_or("land-fixture.json")
            .to_owned(),
        _ => String::from("land-fixture.json"),
    };
}

fn write_settings_and_land(
    folder: &Path,
    settings: &Value,
) -> PathBuf {
    fs::create_dir_all(folder).expect("main fixture folder");
    let settings_path: PathBuf = folder.join("beam.json");
    let text: String = format!(
        "{}\n",
        serde_json::to_string(settings).expect("settings JSON")
    );
    fs::write(settings_path.as_path(), text).expect("settings file");
    let land_path: PathBuf = folder.join(land_name_of(settings));
    fs::write(land_path.as_path(), "{\"find\":\"fix/topic\"}\n").expect("land file");
    return settings_path;
}

fn worktree_count(
    main_path: &Path,
    env: &git_policy_cli_container_tests::remote_branch_commands::BranchEnvironment,
) -> i64 {
    let plain: PlainRemoteBranchCommands = PlainRemoteBranchCommands::new();
    let root: String = main_path.to_string_lossy().into_owned();
    let outcome = plain.git(root.as_str(), &["worktree", "list", "--porcelain"], env);
    if outcome.status != 0 {
        return -2;
    }
    return i64::try_from(worktree_blocks_of(outcome.stdout.as_str()).len()).unwrap_or(-1);
}

fn step_log_files(folder: &Path) -> Vec<Value> {
    let logs = folder.join("step-logs");
    let mut values: Vec<Value> = Vec::new();
    if let Ok(entries) = fs::read_dir(logs.as_path()) {
        let mut names: Vec<String> = entries
            .filter_map(|entry| return entry.ok())
            .map(|entry| return entry.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        for name in names {
            let text: String = fs::read_to_string(logs.join(name.as_str())).expect("step log");
            values.push(object_of(vec![
                ("name", Value::String(name)),
                ("text", Value::String(text)),
            ]));
        }
    }
    return values;
}

#[test]
fn main_cases_match_the_captured_corpus() {
    support::use_utc_timezone();
    for case in fixture_cases() {
        let id: &str = case["id"].as_str().expect("id");
        if case["group"].as_str() != Some("main") {
            continue;
        }
        let suffix: &str = id.strip_prefix("main/").expect("main id prefix");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        let kind: &str = input["kind"].as_str().expect("kind");
        let temp = scratch_root("main-case");
        let env = isolated_environment(temp.path());
        if kind == "missing-settings" {
            let commands = MainCommands::from_case(input);
            let printed: std::cell::RefCell<Vec<String>> = std::cell::RefCell::new(Vec::new());
            let print = |line: String| {
                printed.borrow_mut().push(line);
            };
            let clock: std::cell::Cell<i64> = std::cell::Cell::new(0);
            let mut now = || -> i64 {
                clock.set(clock.get() + 1_000);
                return clock.get();
            };
            let mut sleep = |milliseconds: u64| {
                clock.set(clock.get() + i64::try_from(milliseconds).unwrap_or(0));
            };
            let mut options = BranchRunOptions {
                root: temp.path().to_string_lossy().into_owned(),
                environment: env,
                landing_command: Some(vec![String::from("landing-program")]),
                print: &print,
                now: &mut now,
                sleep: &mut sleep,
                log_directory: Some(temp.path().join("step-logs").to_string_lossy().into_owned()),
            };
            let result = run_branch_check(&[], &commands, &mut options);
            let actual: Value = match result {
                Ok(status) => object_of(vec![
                    ("ok", Value::Bool(true)),
                    ("status", Value::from(status)),
                ]),
                Err(error) => object_of(vec![
                    ("ok", Value::Bool(false)),
                    ("error", error_of(&error)),
                ]),
            };
            assert_eq!(normalize_value(&actual, temp.path()), *expected, "{id}");
            continue;
        }
        let folder: PathBuf = temp.path().join(format!("main-{suffix}"));
        let settings: &Value = &input["settings"];
        let settings_path: PathBuf = write_settings_and_land(folder.as_path(), settings);
        create_repository(folder.as_path(), "fix/topic", &env);
        let main_path: PathBuf = folder.join("main");
        if kind == "dirty-standing" {
            let standing: PathBuf = main_path.join(".claude/worktrees/standing-topic");
            if let Some(parent) = standing.parent() {
                fs::create_dir_all(parent).expect("standing parent");
            }
            let standing_text: String = standing.to_string_lossy().into_owned();
            git_run(
                main_path.as_path(),
                &["worktree", "add", standing_text.as_str(), "fix/topic"],
                &env,
            );
            fs::write(standing.join("uncommitted.txt"), "dirty\n").expect("dirty file");
        }
        let commands = MainCommands::from_case(input);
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
        let log_directory: PathBuf = folder.join("step-logs");
        let argv: Vec<String> = if input["argv"].is_array() {
            input["argv"]
                .as_array()
                .expect("argv array")
                .iter()
                .map(|word| {
                    return materialize_placeholders(
                        word.as_str().expect("argv word"),
                        temp.path().to_string_lossy().as_ref(),
                    );
                })
                .collect()
        } else {
            vec![materialize_placeholders(
                settings_path.to_string_lossy().as_ref(),
                temp.path().to_string_lossy().as_ref(),
            )]
        };
        let mut options = BranchRunOptions {
            root: main_path.to_string_lossy().into_owned(),
            environment: env.clone(),
            landing_command: Some(vec![String::from("landing-program")]),
            print: &print,
            now: &mut now,
            sleep: &mut sleep,
            log_directory: Some(log_directory.to_string_lossy().into_owned()),
        };
        let result = run_branch_check(argv.as_slice(), &commands, &mut options);
        let calls: Value = Value::Array(commands.calls.borrow().clone());
        let mvm_calls: Value = Value::Array(commands.mvm_calls.borrow().clone());
        let landed: Value = Value::Array(commands.landed.borrow().clone());
        let sleeps_value: Value = Value::Array(
            sleeps
                .borrow()
                .iter()
                .map(|value| return Value::from(*value))
                .collect(),
        );
        let printed_value: Value = value_of_strings(printed.borrow().as_slice());
        let actual: Value = match result {
            Ok(status) => {
                let landing_name: String = land_name_of(settings);
                let landing_log_path: PathBuf = folder.join(
                    landing_name
                        .strip_suffix(".json")
                        .map(|stem| return format!("{stem}.log"))
                        .unwrap_or_else(|| return format!("{landing_name}.log")),
                );
                let landing_log: Value = if landing_log_path.exists() {
                    Value::String(
                        fs::read_to_string(landing_log_path.as_path()).expect("landing log"),
                    )
                } else {
                    Value::Null
                };
                let worktree_value: i64 = if input["measureWorktree"].as_bool() == Some(true) {
                    worktree_count(main_path.as_path(), &env)
                } else {
                    -1
                };
                let slots: Value = if input["captureSlots"].as_bool() == Some(true) {
                    let mut slot_words: Vec<String> = commands
                        .calls
                        .borrow()
                        .iter()
                        .map(|call| {
                            let action: &str = call["action"].as_str().expect("action");
                            let slot: &str = call["slot"].as_str().expect("slot");
                            let filters: Vec<String> = call["filterWords"]
                                .as_array()
                                .expect("filters")
                                .iter()
                                .map(|word| return word.as_str().unwrap_or("").to_owned())
                                .collect();
                            return format!("{action}:{}={slot}", filters.join("|"));
                        })
                        .collect();
                    slot_words.sort();
                    value_of_strings(slot_words.as_slice())
                } else {
                    Value::Null
                };
                object_of(vec![
                    ("ok", Value::Bool(true)),
                    ("status", Value::from(status)),
                    ("printed", printed_value),
                    ("calls", calls),
                    ("landed", landed),
                    ("sleeps", sleeps_value),
                    ("logFiles", Value::Array(step_log_files(folder.as_path()))),
                    ("landingLog", landing_log),
                    ("worktreeCount", Value::from(worktree_value)),
                    ("mvmCalls", mvm_calls),
                    ("slots", slots),
                ])
            }
            Err(error) => {
                let worktree_value: i64 = worktree_count(main_path.as_path(), &env);
                if kind == "dirty-standing" {
                    object_of(vec![
                        ("ok", Value::Bool(false)),
                        ("error", error_of(&error)),
                        ("printed", printed_value),
                    ])
                } else {
                    object_of(vec![
                        ("ok", Value::Bool(false)),
                        ("error", error_of(&error)),
                        ("printed", printed_value),
                        ("calls", calls),
                        ("landed", landed),
                        ("sleeps", sleeps_value),
                        ("worktreeCount", Value::from(worktree_value)),
                        ("mvmCalls", mvm_calls),
                    ])
                }
            }
        };
        let mut normalized_actual: Value = normalize_value(&actual, temp.path());
        let mut normalized_expected: Value = normalize_value(expected, temp.path());
        if input["captureSlots"].as_bool() == Some(true) {
            if let Value::Object(map) = &mut normalized_actual {
                map.remove("printed");
            }
            if let Value::Object(map) = &mut normalized_expected {
                map.remove("printed");
            }
        }
        assert_eq!(normalized_actual, normalized_expected, "{id}");
    }
}

/// Keep the production sleep helper referenced by the test crate.
#[test]
fn production_sleep_helper_exists() {
    let start = std::time::Instant::now();
    sleep_milliseconds(1);
    assert!(start.elapsed() >= std::time::Duration::from_millis(1));
}
