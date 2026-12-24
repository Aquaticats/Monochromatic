//! Replay the captured landing cases against the Rust port.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const testCase of landingCases) assert.deepEqual(await run(testCase), testCase.expected);
//! ```

use crate::remote_branch_fixture_support as support;

use git_policy_cli_container_tests::remote_branch_commands::{
    BranchEnvironment,
    LandingCommandRequest,
    PlainRemoteBranchCommands,
    RemoteBranchCommands,
};
use git_policy_cli_container_tests::remote_branch_error::RemoteBranchError;
use git_policy_cli_container_tests::remote_branch_landing::{
    landing_command_words_of,
    landing_log_path_of,
    run_landing_calls,
};
use serde_json::Value;
use std::fs;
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

fn landing_started_of(commands: &ScriptedCommands) -> Value {
    return Value::Array(
        commands
            .landing_requests
            .borrow()
            .iter()
            .map(|request| {
                return object_of(vec![
                    ("program", Value::String(request.program.clone())),
                    (
                        "args",
                        value_of_strings(support::recorded_landing_words(request).as_slice()),
                    ),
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
                    let bin: std::path::PathBuf =
                        folder.join("package/pi-shared/subagent-driver/bin");
                    fs::create_dir_all(bin.as_path()).expect("bin candidate folder");
                    fs::write(
                        bin.join("land-a-finished-branch-onto-main-one-at-a-time.ts"),
                        "// stand-in\n",
                    )
                    .expect("bin candidate");
                }
                if folder_name == "landing-src" {
                    let src: std::path::PathBuf =
                        folder.join("package/pi-shared/subagent-driver/src");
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
                    input["landSettingsPath"]
                        .as_str()
                        .expect("landSettingsPath"),
                );
                assert_eq!(Value::String(actual), *expected, "{id}");
            }
            "runLandingCalls" => {
                let suffix: &str = id.strip_prefix("landing/").expect("landing id prefix");
                let folder = temp.path().join(format!("land-{suffix}"));
                fs::create_dir_all(folder.as_path()).expect("landing folder");
                let folder_text: String = folder.to_string_lossy().into_owned();
                let commands = ScriptedCommands::new().with_landing_answers(&input["answers"]);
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
                                    Value::String(
                                        fs::read_to_string(log_path.as_path())
                                            .expect("landing log"),
                                    )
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
                            (
                                "statuses",
                                Value::Array(
                                    statuses
                                        .iter()
                                        .map(|value| return Value::from(*value))
                                        .collect(),
                                ),
                            ),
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

/// The real landing command gets the settings from its standard input.
///
/// The settings lack the field `find`,
/// so the command refuses them by that name before it touches a repository.
/// A settings file handed over as a word would be refused for the word instead.
#[test]
fn the_real_landing_command_reads_the_settings_file_it_is_handed() {
    let root: std::path::PathBuf =
        git_policy_cli_container_tests::container_image_base_image_constants::repository_root();
    let root_text: String = root.to_string_lossy().into_owned();
    let words: Vec<String> =
        landing_command_words_of(root_text.as_str()).expect("the landing command stands");
    let temp = scratch_root("landing-real-command");
    let settings: std::path::PathBuf = temp.path().join("landing.json");
    fs::write(settings.as_path(), "{\"subject\":\"a merge\"}\n").expect("settings are written");
    let request = LandingCommandRequest {
        program: words[0].clone(),
        args: words[1..].to_vec(),
        settings_path: settings.to_string_lossy().into_owned(),
        cwd: root_text,
        environment: BranchEnvironment::from_process(),
    };
    let outcome = PlainRemoteBranchCommands::new()
        .landing(&request)
        .expect("the landing command starts");
    let said: String = format!("{}{}", outcome.stdout, outcome.stderr);
    assert_eq!(outcome.status, 1, "{said}");
    assert!(
        said.contains("the settings file's find is required"),
        "{said}"
    );
}

/// A settings file that is not there is named before any command starts.
#[test]
fn a_missing_landing_settings_file_is_named() {
    let temp = scratch_root("landing-missing-settings");
    let settings: String = temp
        .path()
        .join("absent.json")
        .to_string_lossy()
        .into_owned();
    let request = LandingCommandRequest {
        program: String::from("a-program-that-must-not-start"),
        args: Vec::new(),
        settings_path: settings.clone(),
        cwd: temp.path().to_string_lossy().into_owned(),
        environment: BranchEnvironment::empty(),
    };
    let error: RemoteBranchError = PlainRemoteBranchCommands::new()
        .landing(&request)
        .expect_err("a missing settings file is refused");
    assert!(
        error.message().contains(settings.as_str()),
        "{}",
        error.message()
    );
}
