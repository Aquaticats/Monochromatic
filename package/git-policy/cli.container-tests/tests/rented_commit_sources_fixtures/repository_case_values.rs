//! JSON outcome builders and repository setup shared by the repository fixture cases.

use git_policy_cli_container_tests::rented_commit_error::RentedMachineError;
use git_policy_cli_container_tests::rented_commit_git_query::PlainGit;
use git_policy_cli_container_tests::rented_commit_published::RemoteRefsAnswer;
use git_policy_cli_container_tests::rented_commit_source::RentedCommitSource;
use serde_json::Value;
use std::path::Path;

use super::fixture_files_environment_and_programs::RepositoryFixture;
use super::fixture_files_environment_and_programs::git_run;
use super::fixture_files_environment_and_programs::object_value;
use super::fixture_files_environment_and_programs::string_array;
use super::fixture_files_environment_and_programs::strings;

/// Build one successful operation outcome.
pub fn success(value: Value) -> Value {
    return object_value(vec![("ok", Value::Bool(true)), ("value", value)]);
}

/// Build one refused operation outcome with its stable name and message.
pub fn refusal(error: RentedMachineError) -> Value {
    let error_value: Value = object_value(vec![
        ("name", Value::String(String::from(error.name()))),
        ("message", Value::String(String::from(error.message()))),
    ]);
    return object_value(vec![("ok", Value::Bool(false)), ("error", error_value)]);
}

/// Build one optional remote or branch name as a fixture value.
pub fn optional_name(value: Option<String>) -> Value {
    return match value {
        Some(name) => Value::String(name),
        None => object_value(vec![("kind", Value::String(String::from("not-found")))]),
    };
}

/// Build one commit-source operation outcome.
pub fn source_outcome(result: Result<RentedCommitSource, RentedMachineError>) -> Value {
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

/// Build one remote-refs operation outcome.
pub fn refs_outcome(answer: RemoteRefsAnswer) -> Value {
    return match answer {
        RemoteRefsAnswer::Read {
            shas,
        } => {
            let values: Vec<String> = shas.into_iter().collect();
            return success(object_value(vec![
                ("kind", Value::String(String::from("read"))),
                ("shas", string_array(values.as_slice())),
            ]));
        }
        RemoteRefsAnswer::Unanswered => success(object_value(vec![(
            "kind",
            Value::String(String::from("unanswered")),
        )])),
    };
}

/// Replace fixture placeholders in a captured expected outcome.
pub fn normalized_expected(
    expected: &Value,
    fixture: &RepositoryFixture,
) -> Value {
    let root_text: String = fixture.folder.to_string_lossy().into_owned();
    let bare_text: String = fixture.bare.to_string_lossy().into_owned();
    return replace_strings(
        expected,
        &[
            ("<root>", root_text.as_str()),
            ("<bare>", bare_text.as_str()),
            ("<commit>", fixture.commit.as_str()),
        ],
    );
}

fn replace_strings(
    value: &Value,
    replacements: &[(&str, &str)],
) -> Value {
    return match value {
        Value::String(text) => {
            let mut result: String = text.clone();
            for (from, to) in replacements {
                result = result.replace(from, to);
            }
            return Value::String(result);
        }
        Value::Array(entries) => {
            let mut mapped: Vec<Value> = Vec::new();
            for entry in entries {
                mapped.push(replace_strings(entry, replacements));
            }
            return Value::Array(mapped);
        }
        Value::Object(map) => {
            let mut result: serde_json::Map<String, Value> = serde_json::Map::new();
            for (key, entry) in map {
                result.insert(key.clone(), replace_strings(entry, replacements));
            }
            return Value::Object(result);
        }
        other => other.clone(),
    };
}

/// Add the fixture remote names and configuration to one checkout.
pub fn build_remote_name_repository(
    scratch: &Path,
    input: &Value,
) -> RepositoryFixture {
    let fixture: RepositoryFixture = super::fixture_files_environment_and_programs::make_repository(
        scratch, None, false, false, "main",
    );
    let git: PlainGit = super::fixture_files_environment_and_programs::fixture_git(scratch);
    let remotes: &Vec<Value> = input["remotes"].as_array().expect("remotes array");
    for pair in remotes {
        let words: Vec<String> = strings(pair);
        git_run(
            &git,
            fixture.checkout.as_path(),
            &["remote", "add", words[0].as_str(), words[1].as_str()],
        );
    }
    let config: &Vec<Value> = input["config"].as_array().expect("config array");
    for pair in config {
        let words: Vec<String> = strings(pair);
        git_run(
            &git,
            fixture.checkout.as_path(),
            &["config", words[0].as_str(), words[1].as_str()],
        );
    }
    if input["detached"].as_bool().unwrap_or(false) {
        git_run(
            &git,
            fixture.checkout.as_path(),
            &["checkout", "--quiet", "--detach", fixture.commit.as_str()],
        );
    }
    return fixture;
}

/// Add the local bare remote path as origin and push main to it.
pub fn push_local_remote(
    git: &PlainGit,
    fixture: &RepositoryFixture,
) {
    let bare_text: String = fixture.bare.to_string_lossy().into_owned();
    git_run(
        git,
        fixture.checkout.as_path(),
        &["remote", "add", "origin", bare_text.as_str()],
    );
    git_run(
        git,
        fixture.checkout.as_path(),
        &["push", "--quiet", "origin", "main"],
    );
}
