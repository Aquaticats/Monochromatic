use git_policy_cli_container_tests::rented_commit_error::RentedMachineError;
use git_policy_cli_container_tests::rented_commit_git_query::git_query_outcome_of;
use git_policy_cli_container_tests::rented_commit_git_query::git_setting_of;
use git_policy_cli_container_tests::rented_commit_remote::branch_holding_of;
use git_policy_cli_container_tests::rented_commit_remote::remote_name_of;
use git_policy_cli_container_tests::rented_commit_source::RentedCommitSource;
use serde_json::Value;
use std::collections::BTreeSet;

use super::fixture_files_environment_and_programs::object_value;
use super::fixture_files_environment_and_programs::read_fixture;
use super::fixture_files_environment_and_programs::string_array;
use super::fixture_files_environment_and_programs::strings;
use super::injected_git_stand_in::ScriptedGit;

fn success(value: Value) -> Value {
    return object_value(vec![("ok", Value::Bool(true)), ("value", value)]);
}

fn refusal(error: RentedMachineError) -> Value {
    let error_value: Value = object_value(vec![
        ("name", Value::String(String::from(error.name()))),
        ("message", Value::String(String::from(error.message()))),
    ]);
    return object_value(vec![("ok", Value::Bool(false)), ("error", error_value)]);
}

fn optional_name(value: Option<String>) -> Value {
    return match value {
        Some(name) => Value::String(name),
        None => object_value(vec![("kind", Value::String(String::from("not-found")))]),
    };
}

fn remote_refs_value(
    answer: git_policy_cli_container_tests::rented_commit_published::RemoteRefsAnswer
) -> Value {
    return match answer {
        git_policy_cli_container_tests::rented_commit_published::RemoteRefsAnswer::Read {
            shas,
        } => {
            let values: Vec<String> = shas.into_iter().collect();
            return object_value(vec![
                ("kind", Value::String(String::from("read"))),
                ("shas", string_array(values.as_slice())),
            ]);
        }
        git_policy_cli_container_tests::rented_commit_published::RemoteRefsAnswer::Unanswered => {
            object_value(vec![("kind", Value::String(String::from("unanswered")))])
        }
    };
}

fn source_value(result: Result<RentedCommitSource, RentedMachineError>) -> Value {
    return match result {
        Ok(RentedCommitSource::Fetch {
            fetched,
        }) => success(object_value(vec![
            ("kind", Value::String(String::from("fetch"))),
            ("commit", Value::String(fetched.commit)),
            ("remoteUrl", Value::String(fetched.remote_url)),
        ])),
        Ok(RentedCommitSource::Push {
            reason,
        }) => success(object_value(vec![
            ("kind", Value::String(String::from("push"))),
            ("reason", Value::String(reason)),
        ])),
        Err(error) => refusal(error),
    };
}

#[test]
fn injected_git_cases_match_the_committed_fixture() {
    let fixture: Value = read_fixture("injected-git-cases.json");
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("cases array");
    let mut operations: BTreeSet<String> = BTreeSet::new();
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let input: &Value = &case["input"];
        let expected: &Value = &case["outcome"];
        let operation: &str = input["operation"].as_str().expect("operation");
        operations.insert(operation.to_string());
        let root: String = input["root"].as_str().expect("root").to_string();
        let git = ScriptedGit::from_input(input);
        let actual: Value = match operation {
            "head-commit" => {
                match git_policy_cli_container_tests::rented_commit_published::head_commit_of(
                    &git,
                    root.as_str(),
                ) {
                    Ok(commit) => success(Value::String(commit)),
                    Err(error) => refusal(error),
                }
            }
            "remote-refs" => {
                let remote: &str = input["remote"].as_str().expect("remote");
                success(remote_refs_value(
                    git_policy_cli_container_tests::rented_commit_published::remote_refs_of(
                        &git,
                        root.as_str(),
                        remote,
                    ),
                ))
            }
            "is-published" => {
                let remote: &str = input["remote"].as_str().expect("remote");
                let commit: &str = input["commit"].as_str().expect("commit");
                let shas: BTreeSet<String> = strings(&input["shas"]).into_iter().collect();
                let published = git_policy_cli_container_tests::rented_commit_published::is_published_at_remote_of(
                    &git,
                    root.as_str(),
                    remote,
                    commit,
                    &shas,
                );
                success(Value::Bool(published))
            }
            "git-setting" => {
                let key: &str = input["key"].as_str().expect("key");
                success(optional_name(git_setting_of(&git, root.as_str(), key)))
            }
            "remote-name" => success(optional_name(remote_name_of(&git, root.as_str()))),
            "branch-holding" => {
                let commit: &str = input["commit"].as_str().expect("commit");
                success(optional_name(branch_holding_of(
                    &git,
                    root.as_str(),
                    commit,
                )))
            }
            "commit-source" => source_value(
                git_policy_cli_container_tests::rented_commit_source::commit_source_of(
                    &git,
                    root.as_str(),
                ),
            ),
            "git-query" => {
                let words: Vec<String> = strings(&input["args"]);
                let borrowed: Vec<&str> = words.iter().map(|word| return word.as_str()).collect();
                let outcome = git_query_outcome_of(&git, root.as_str(), borrowed.as_slice());
                let status_value: Value =
                    Value::Number(serde_json::Number::from(i64::from(outcome.status)));
                success(object_value(vec![
                    ("status", status_value),
                    ("stdout", Value::String(outcome.stdout)),
                ]))
            }
            other => panic!("unknown injected operation {other} in {name}"),
        };
        assert_eq!(actual, *expected, "{name}");
        if name.starts_with("commitSourceOf:accepted-fetch-with-credentials-stripped") {
            let rendered: String = serde_json::to_string(&actual).expect("outcome serializes");
            assert!(
                !rendered.contains("secret"),
                "credential must not appear in {name}"
            );
            assert!(
                !rendered.contains("token"),
                "token word must not appear in {name}"
            );
        }
    }
    assert!(!operations.is_empty(), "fixture has operations");
}
