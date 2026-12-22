//! Replay the captured landing cases against the Rust port.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const testCase of landingCases) assert.deepEqual(await run(testCase), testCase.expected);
//! ```

use crate::remote_branch_fixture_support as support;

use git_policy_cli_container_tests::remote_branch_commands::BranchEnvironment;
use git_policy_cli_container_tests::remote_branch_error::RemoteBranchError;
use git_policy_cli_container_tests::remote_branch_landing::{
    landing_command_words_of, landing_log_path_of, run_landing_calls,
};
use serde_json::Value;
use std::fs;
use support::remote_branch_scripted_commands::ScriptedCommands;
use support::{
    fixture_cases, normalize_value, object_of, scratch_root, strings_of, value_of_strings,
};

fn error_object(error: &RemoteBranchError) -> Value {
    return object_of(vec![
        ("name", Value::String(error.name().to_owned())),
        ("message", Value::String(error.message().to_owned())),
    ]);
}

fn landing_started_of(commands: &ScriptedCommands) -> Value {
    return Value::Array(
        commands
            .landing_requests
            .borrow()
            .iter()
            .map(|request| {
                return object_of(vec![
                    ("program", Value::String(request.program.clone())),
                    ("args", value_of_strings(request.args.as_slice())),
                    ("cwd", Value::String(request.cwd.clone())),
                ]);
            })
            .collect(),
    );
}

#[test]
fn landing_cases_match_the_captured_corpus() {
    for case in fixture_cases() {
        let id: &str = case["id"].as_str().expect("id");
        if case["group"].as_str() != Some("landing") {
            continue;
        }
        let operation: &str = case["operation"].as_str().expect("operation");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        let temp = scratch_root("landing-case");
        let root_text: String = temp.path().to_string_lossy().into_owned();
        match operation {
            "landingCommandWordsOf" => {
                let folder_name: &str = match id {
                    "landing/landingCommandWordsOf-fallback" => "landing-empty",
                    "landing/landingCommandWordsOf-bin" => "landing-bin",
                    _ => "landing-src",
                };
                let folder = temp.path().join(folder_name);
                if folder_name == "landing-bin" || folder_name == "landing-src" {
                    let bin: std::path::PathBuf = folder.join("package/pi-shared/subagent-driver/bin");
                    fs::create_dir_all(bin.as_path()).expect("bin candidate folder");
                    fs::write(
                        bin.join("land-a-finished-branch-onto-main-one-at-a-time.ts"),
                        "// stand-in\n",
                    )
                    .expect("bin candidate");
                }
                if folder_name == "landing-src" {
                    let src: std::path::PathBuf = folder.join("package/pi-shared/subagent-driver/src");
                    fs::create_dir_all(src.as_path()).expect("src candidate folder");
                    fs::write(
                        src.join("land-a-finished-branch-onto-main-one-at-a-time.ts"),
                        "// stand-in\n",
                    )
                    .expect("src candidate");
                }
                let root: String = folder.to_string_lossy().into_owned();
                let actual: Value = value_of_strings(
                    landing_command_words_of(root.as_str())
                        .expect("landing words")
                        .as_slice(),
                );
                assert_eq!(normalize_value(&actual, temp.path()), *expected, "{id}");
            }
            "landingLogPathOf" => {
                let actual: String = landing_log_path_of(
                    input["landSettingsPath"].as_str().expect("landSettingsPath"),
                );
                assert_eq!(Value::String(actual), *expected, "{id}");
            }
            "runLandingCalls" => {
                let suffix: &str = id.strip_prefix("landing/").expect("landing id prefix");
                let folder = temp.path().join(format!("land-{suffix}"));
                fs::create_dir_all(folder.as_path()).expect("landing folder");
                let folder_text: String = folder.to_string_lossy().into_owned();
                let commands = ScriptedCommands::new()
                    .with_landing_answers(&input["answers"]);
                let entries: Vec<String> = strings_of(&input["landEntries"]);
                let landing_command: Vec<String> = strings_of(&input["landingCommand"]);
                let printed: std::cell::RefCell<Vec<String>> = std::cell::RefCell::new(Vec::new());
                let print = |line: String| {
                    printed.borrow_mut().push(line);
                };
                let mut env: BranchEnvironment = BranchEnvironment::empty();
                env.insert("PATH", "/usr/bin:/bin");
                let result = run_landing_calls(
                    &commands,
                    entries.as_slice(),
                    folder_text.as_str(),
                    root_text.as_str(),
                    landing_command.as_slice(),
                    &env,
                    "qa",
                    "qb",
                    &print,
                );
                let started: Value = landing_started_of(&commands);
                let printed_value: Value = value_of_strings(printed.borrow().as_slice());
                let actual: Value = match result {
                    Ok(statuses) => {
                        let logs: Vec<Value> = entries
                            .iter()
                            .map(|entry| {
                                let log_path = folder.join(entry.replace(".json", ".log"));
                                let text: Value = if log_path.exists() {
                                    Value::String(fs::read_to_string(log_path.as_path()).expect("landing log"))
                                } else {
                                    Value::Null
                                };
                                return object_of(vec![
                                    ("entry", Value::String(entry.clone())),
                                    ("text", text),
                                ]);
                            })
                            .collect();
                        object_of(vec![
                            ("ok", Value::Bool(true)),
                            ("statuses", Value::Array(statuses.iter().map(|value| return Value::from(*value)).collect())),
                            ("started", started),
                            ("printed", printed_value),
                            ("logs", Value::Array(logs)),
                        ])
                    }
                    Err(error) => object_of(vec![
                        ("ok", Value::Bool(false)),
                        ("error", error_object(&error)),
                        ("started", started),
                        ("printed", printed_value),
                    ]),
                };
                assert_eq!(normalize_value(&actual, temp.path()), *expected, "{id}");
            }
            other => panic!("unknown landing operation {other} in {id}"),
        }
    }
}
