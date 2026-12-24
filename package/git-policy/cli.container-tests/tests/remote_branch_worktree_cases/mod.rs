//! Replay the captured worktree and branching cases against the Rust port.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const testCase of worktreeAndBranchingCases) assert.deepEqual(run(testCase), testCase.expected);
//! ```

use crate::remote_branch_fixture_support as support;

use git_policy_cli_container_tests::remote_branch_branching::{
    assert_worktree_clean,
    head_commit_of_worktree,
    merge_main_into_branch_if_asked,
    publish_branch_to_origin,
    wait_for_published_of,
    worktree_changes_of,
};
use git_policy_cli_container_tests::remote_branch_commands::BranchEnvironment;
use git_policy_cli_container_tests::remote_branch_error::RemoteBranchError;
use git_policy_cli_container_tests::remote_branch_worktree::{
    ensure_worktree_for_branch,
    is_a_file_at,
    main_checkout_of,
    remove_made_worktree,
    standing_worktree_of,
    worktree_blocks_of,
};
use serde_json::Value;
use std::fs;
use std::path::Path;
use support::remote_branch_scripted_commands::ScriptedCommands;
use support::{
    fixture_cases,
    materialize_placeholders,
    normalize_value,
    object_of,
    outcome_value,
    scratch_root,
    strings_of,
    value_of_strings,
};

fn scripted_actual(
    result: Result<Value, RemoteBranchError>,
    commands: &ScriptedCommands,
    root: &Path,
) -> Value {
    let mut value: Value = outcome_value(result);
    let calls: Value = Value::Array(commands.git_calls.borrow().clone());
    if let Value::Object(map) = &mut value {
        map.insert(String::from("calls"), calls);
    }
    return normalize_value(&value, root);
}

fn printed_value(lines: &[String]) -> Value {
    return object_of(vec![("printed", value_of_strings(lines))]);
}

#[test]
fn worktree_cases_match_the_captured_corpus() {
    let env: BranchEnvironment = BranchEnvironment::empty();
    for case in fixture_cases() {
        let id: &str = case["id"].as_str().expect("id");
        if case["group"].as_str() != Some("worktree") {
            continue;
        }
        let operation: &str = case["operation"].as_str().expect("operation");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        if operation == "worktreeBlocksOf" {
            let blocks: Vec<Value> = worktree_blocks_of(input["text"].as_str().expect("text"))
                .into_iter()
                .map(|lines| return value_of_strings(lines.as_slice()))
                .collect();
            assert_eq!(Value::Array(blocks), *expected, "{id}");
            continue;
        }
        let temp = scratch_root("worktree-case");
        let root_text: String = temp.path().to_string_lossy().into_owned();
        fs::create_dir_all(temp.path().join("repo")).expect("repo folder");
        let commands = ScriptedCommands::new().with_git_answers(&input["answers"], temp.path());
        let actual: Value = match operation {
            "mainCheckoutOf" => {
                let root: String = materialize_placeholders(
                    input["root"].as_str().expect("root"),
                    root_text.as_str(),
                );
                let result: Result<Value, RemoteBranchError> =
                    main_checkout_of(&commands, root.as_str(), &env)
                        .map(|value| return Value::String(value));
                scripted_actual(result, &commands, temp.path())
            }
            "standingWorktreeOf" => {
                let root: String = materialize_placeholders(
                    input["repositoryRoot"].as_str().expect("repositoryRoot"),
                    root_text.as_str(),
                );
                let branch: &str = input["branch"].as_str().expect("branch");
                let result: Result<Value, RemoteBranchError> =
                    standing_worktree_of(&commands, root.as_str(), branch, &env).map(|value| {
                        match value {
                            Some(path) => return Value::String(path),
                            None => {
                                return object_of(vec![(
                                    "kind",
                                    Value::String(String::from("none")),
                                )]);
                            }
                        }
                    });
                scripted_actual(result, &commands, temp.path())
            }
            "isAFileAt" => {
                let path: String = materialize_placeholders(
                    input["path"].as_str().expect("path"),
                    root_text.as_str(),
                );
                if path.ends_with("a-file") {
                    fs::write(path.as_str(), "x").expect("file fixture");
                } else if path.ends_with("a-folder") {
                    fs::create_dir_all(path.as_str()).expect("folder fixture");
                }
                let result: Result<Value, RemoteBranchError> =
                    is_a_file_at(path.as_str()).map(|value| return Value::Bool(value));
                scripted_actual(result, &commands, temp.path())
            }
            "removeMadeWorktree" => {
                let root: String = materialize_placeholders(
                    input["repositoryRoot"].as_str().expect("repositoryRoot"),
                    root_text.as_str(),
                );
                let worktree: String = materialize_placeholders(
                    input["worktree"].as_str().expect("worktree"),
                    root_text.as_str(),
                );
                let lines: std::cell::RefCell<Vec<String>> = std::cell::RefCell::new(Vec::new());
                let print = |line: String| {
                    lines.borrow_mut().push(line);
                };
                remove_made_worktree(&commands, root.as_str(), worktree.as_str(), &env, &print);
                let result: Result<Value, RemoteBranchError> =
                    Ok(printed_value(lines.borrow().as_slice()));
                scripted_actual(result, &commands, temp.path())
            }
            "ensureWorktreeForBranch" => {
                let root: String = materialize_placeholders(
                    input["repositoryRoot"].as_str().expect("repositoryRoot"),
                    root_text.as_str(),
                );
                if id.ends_with("ensure-standing-half-removed") {
                    fs::create_dir_all(temp.path().join("half")).expect("half folder");
                }
                let branch: &str = input["branch"].as_str().expect("branch");
                let lines: std::cell::RefCell<Vec<String>> = std::cell::RefCell::new(Vec::new());
                let print = |line: String| {
                    lines.borrow_mut().push(line);
                };
                let result: Result<Value, RemoteBranchError> =
                    ensure_worktree_for_branch(&commands, root.as_str(), branch, &env, &print).map(
                        |ensured| {
                            return object_of(vec![
                                ("worktree", Value::String(ensured.worktree)),
                                (
                                    "madeWorktree",
                                    match ensured.made_worktree {
                                        Some(path) => Value::String(path),
                                        None => Value::Null,
                                    },
                                ),
                                ("printed", value_of_strings(lines.borrow().as_slice())),
                            ]);
                        },
                    );
                scripted_actual(result, &commands, temp.path())
            }
            other => panic!("unknown worktree operation {other} in {id}"),
        };
        assert_eq!(actual, normalize_value(expected, temp.path()), "{id}");
    }
}

#[test]
fn branching_cases_match_the_captured_corpus() {
    support::use_utc_timezone();
    let env: BranchEnvironment = BranchEnvironment::empty();
    for case in fixture_cases() {
        let id: &str = case["id"].as_str().expect("id");
        if case["group"].as_str() != Some("branching") {
            continue;
        }
        let operation: &str = case["operation"].as_str().expect("operation");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        if operation == "waitForPublishedOf" {
            let head: &str = input["head"].as_str().expect("head");
            let answers: Vec<String> = strings_of(&input["answers"]);
            let mut index: usize = 0;
            let mut read_remote = || -> String {
                if let Some(answer) = answers.get(index) {
                    index += 1;
                    return answer.clone();
                }
                if answers.is_empty() {
                    return String::new();
                }
                return head.to_owned();
            };
            let sleeps: std::cell::RefCell<Vec<u64>> = std::cell::RefCell::new(Vec::new());
            let clock: std::cell::Cell<i64> = std::cell::Cell::new(0);
            let mut sleep = |milliseconds: u64| {
                sleeps.borrow_mut().push(milliseconds);
                clock.set(clock.get() + i64::try_from(milliseconds).unwrap_or(0));
            };
            let mut now = || -> i64 {
                return clock.get();
            };
            let result = wait_for_published_of(head, &mut read_remote, &mut sleep, &mut now);
            let recorded: Vec<u64> = sleeps.borrow().clone();
            let actual: Value = match result {
                Ok(()) => object_of(vec![(
                    "sleeps",
                    Value::Array(
                        recorded
                            .iter()
                            .map(|value| return Value::from(*value))
                            .collect(),
                    ),
                )]),
                Err(error) => object_of(vec![
                    ("ok", Value::Bool(false)),
                    (
                        "error",
                        object_of(vec![
                            ("name", Value::String(error.name().to_owned())),
                            ("message", Value::String(error.message().to_owned())),
                        ]),
                    ),
                    ("sleepCount", Value::from(recorded.len())),
                    ("sleepTotal", Value::from(recorded.iter().sum::<u64>())),
                ]),
            };
            assert_eq!(actual, *expected, "{id}");
            continue;
        }
        let temp = scratch_root("branching-case");
        let root_text: String = temp.path().to_string_lossy().into_owned();
        fs::create_dir_all(temp.path().join("repo")).expect("repo folder");
        let commands = ScriptedCommands::new().with_git_answers(&input["answers"], temp.path());
        let actual: Value = match operation {
            "worktreeChangesOf" => {
                let worktree: String = materialize_placeholders(
                    input["worktree"].as_str().expect("worktree"),
                    root_text.as_str(),
                );
                let result: Result<Value, RemoteBranchError> =
                    worktree_changes_of(&commands, worktree.as_str(), &env)
                        .map(|value| return Value::String(value));
                scripted_actual(result, &commands, temp.path())
            }
            "assertWorktreeClean" => {
                let worktree: String = materialize_placeholders(
                    input["worktree"].as_str().expect("worktree"),
                    root_text.as_str(),
                );
                let result: Result<Value, RemoteBranchError> =
                    assert_worktree_clean(&commands, worktree.as_str(), &env)
                        .map(|()| return Value::Null);
                scripted_actual(result, &commands, temp.path())
            }
            "mergeMainIntoBranchIfAsked" => {
                let worktree: String = materialize_placeholders(
                    input["worktree"].as_str().expect("worktree"),
                    root_text.as_str(),
                );
                let merge_main: bool = input["mergeMain"].as_bool().expect("mergeMain");
                let lines: std::cell::RefCell<Vec<String>> = std::cell::RefCell::new(Vec::new());
                let print = |line: String| {
                    lines.borrow_mut().push(line);
                };
                let mut now = || -> i64 {
                    return 0;
                };
                let result: Result<Value, RemoteBranchError> = merge_main_into_branch_if_asked(
                    &commands,
                    worktree.as_str(),
                    merge_main,
                    &env,
                    &print,
                    &mut now,
                )
                .map(|()| return printed_value(lines.borrow().as_slice()));
                scripted_actual(result, &commands, temp.path())
            }
            "headCommitOfWorktree" => {
                let worktree: String = materialize_placeholders(
                    input["worktree"].as_str().expect("worktree"),
                    root_text.as_str(),
                );
                let result: Result<Value, RemoteBranchError> =
                    head_commit_of_worktree(&commands, worktree.as_str(), &env)
                        .map(|value| return Value::String(value));
                scripted_actual(result, &commands, temp.path())
            }
            "publishBranchToOrigin" => {
                let worktree: String = materialize_placeholders(
                    input["worktree"].as_str().expect("worktree"),
                    root_text.as_str(),
                );
                let branch: &str = input["branch"].as_str().expect("branch");
                let head: &str = input["head"].as_str().expect("head");
                let lines: std::cell::RefCell<Vec<String>> = std::cell::RefCell::new(Vec::new());
                let print = |line: String| {
                    lines.borrow_mut().push(line);
                };
                let clock: std::cell::Cell<i64> = std::cell::Cell::new(0);
                let mut now = || -> i64 {
                    return clock.get();
                };
                let mut sleep = |milliseconds: u64| {
                    clock.set(clock.get() + i64::try_from(milliseconds).unwrap_or(0));
                };
                let result: Result<Value, RemoteBranchError> = publish_branch_to_origin(
                    &commands,
                    worktree.as_str(),
                    branch,
                    head,
                    &env,
                    &print,
                    &mut now,
                    &mut sleep,
                )
                .map(|()| return printed_value(lines.borrow().as_slice()));
                scripted_actual(result, &commands, temp.path())
            }
            other => panic!("unknown branching operation {other} in {id}"),
        };
        assert_eq!(actual, normalize_value(expected, temp.path()), "{id}");
    }
}
