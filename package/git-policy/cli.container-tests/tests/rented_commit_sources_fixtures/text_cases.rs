use git_policy_cli_container_tests::rented_commit_address::AnonymousRemoteUrl;
use git_policy_cli_container_tests::rented_commit_address::anonymous_remote_url_of;
use git_policy_cli_container_tests::rented_commit_address::is_full_commit_hash_of;
use git_policy_cli_container_tests::rented_commit_checkout::CommitCheckoutOptions;
use git_policy_cli_container_tests::rented_commit_checkout::anonymous_git_environment_lines_of;
use git_policy_cli_container_tests::rented_commit_checkout::anonymous_git_environment_unset_line_of;
use git_policy_cli_container_tests::rented_commit_checkout::commit_checkout_lines_of;
use git_policy_cli_container_tests::rented_commit_checkout::commit_fetch_script_of;
use git_policy_cli_container_tests::rented_commit_remote::push_command_of;
use super::fixture_files_environment_and_programs::object_value;
use super::fixture_files_environment_and_programs::read_fixture;
use super::fixture_files_environment_and_programs::string_array;
use super::fixture_files_environment_and_programs::strings;
use serde_json::Value;

fn address_value(value: AnonymousRemoteUrl) -> Value {
    return match value {
        AnonymousRemoteUrl::Anonymous {
            url,
        } => object_value(vec![
            ("kind", Value::String(String::from("anonymous"))),
            ("url", Value::String(url)),
        ]),
        AnonymousRemoteUrl::Refused => {
            object_value(vec![("kind", Value::String(String::from("refused")))])
        }
    };
}

#[test]
fn address_cases_match_the_committed_fixture() {
    let fixture: Value = read_fixture("address-cases.json");
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("cases array");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let input: &Value = &case["input"];
        let expected: &Value = &case["outcome"];
        if name.starts_with("isFullCommitHashOf:") {
            let text: &str = input["text"].as_str().expect("text input");
            let value: Value = Value::Bool(is_full_commit_hash_of(text));
            assert_eq!(
                object_value(vec![("ok", Value::Bool(true)), ("value", value)]),
                *expected,
                "{name}"
            );
            continue;
        }
        if name.starts_with("anonymousRemoteUrlOf:") {
            let url: &str = input["url"].as_str().expect("url input");
            let value: Value = address_value(anonymous_remote_url_of(url));
            assert_eq!(
                object_value(vec![("ok", Value::Bool(true)), ("value", value)]),
                *expected,
                "{name}"
            );
            continue;
        }
        panic!("unknown address fixture case {name}");
    }
}

#[test]
fn checkout_text_cases_match_the_committed_fixture() {
    let fixture: Value = read_fixture("checkout-script-cases.json");
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("cases array");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let input: &Value = &case["input"];
        let expected_value: &Value = &case["outcome"]["value"];
        if name.starts_with("commitCheckoutLinesOf:") {
            let repository_dir: &str = input["repositoryDir"].as_str().expect("repositoryDir");
            let remote_url: &str = input["remoteUrl"].as_str().expect("remoteUrl");
            let commit: &str = input["commit"].as_str().expect("commit");
            let git_prefix: &str = input
                .get("gitPrefix")
                .and_then(Value::as_str)
                .unwrap_or("");
            let before_init_lines: Vec<String> = match input.get("beforeInitLines") {
                Some(value) => strings(value),
                None => Vec::new(),
            };
            let options: CommitCheckoutOptions<'_> = CommitCheckoutOptions {
                repository_dir,
                remote_url,
                commit,
                git_prefix,
                before_init_lines: before_init_lines.as_slice(),
            };
            let actual: Value = string_array(commit_checkout_lines_of(&options).as_slice());
            assert_eq!(actual, *expected_value, "{name}");
            continue;
        }
        if name.starts_with("commitFetchScriptOf:{") {
            let repository_dir: &str = input["repositoryDir"].as_str().expect("repositoryDir");
            let remote_url: &str = input["remoteUrl"].as_str().expect("remoteUrl");
            let commit: &str = input["commit"].as_str().expect("commit");
            let actual: String = commit_fetch_script_of(repository_dir, remote_url, commit);
            assert_eq!(Value::String(actual), *expected_value, "{name}");
            continue;
        }
        if name == "anonymousGitEnvironmentLinesOf" {
            let actual: Value = string_array(anonymous_git_environment_lines_of().as_slice());
            assert_eq!(actual, *expected_value, "{name}");
            continue;
        }
        if name == "anonymousGitEnvironmentUnsetLineOf" {
            let actual: String = anonymous_git_environment_unset_line_of();
            assert_eq!(Value::String(actual), *expected_value, "{name}");
            continue;
        }
        if name.starts_with("pushCommandOf:") {
            let remote_name: &str = input["remote"].as_str().expect("remote");
            let commit: &str = input["commit"].as_str().expect("commit");
            let branch: Option<&str> = input.get("branch").and_then(Value::as_str);
            let actual: String = push_command_of(remote_name, commit, branch);
            assert_eq!(Value::String(actual), *expected_value, "{name}");
            continue;
        }
        if name.starts_with("commitFetchScriptOf:accepted-")
            || name.starts_with("commitFetchScriptOf:rejected-")
        {
            // The shell-run cases need disposable repositories and run in their own test file.
            continue;
        }
        panic!("unknown checkout fixture case {name}");
    }
}
