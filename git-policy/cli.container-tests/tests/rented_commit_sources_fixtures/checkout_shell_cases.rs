use super::fixture_files_environment_and_programs::RepositoryFixture;
use super::fixture_files_environment_and_programs::fixture_git;
use super::fixture_files_environment_and_programs::git_stdout;
use super::fixture_files_environment_and_programs::make_repository;
use super::fixture_files_environment_and_programs::object_value;
use super::fixture_files_environment_and_programs::read_fixture;
use super::fixture_files_environment_and_programs::run_fixture_program;
use super::fixture_files_environment_and_programs::scratch_dir;
use git_policy_cli_container_tests::rented_commit_checkout::commit_fetch_script_of;
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::process::Output;

const FIXTURE_REMOTE_URL: &str = "https://example.invalid/owner/repo.git";

fn normalized(
    text: &str,
    fixture: &RepositoryFixture,
) -> String {
    let folder_text: String = fixture.folder.to_string_lossy().into_owned();
    let bare_text: String = fixture.bare.to_string_lossy().into_owned();
    return text
        .replace(fixture.commit.as_str(), "<commit>")
        .replace(folder_text.as_str(), "<root>")
        .replace(bare_text.as_str(), "<bare>");
}

/// How the line of the remote side begins when it refuses a commit.
/// A fetch over `file://` ends its `git upload-pack` as soon as it has read the refusal,
/// at times before that program has written this line.
const LINE_OF_THE_REMOTE_SIDE: &str = "fatal: git upload-pack: ";

/// Sort the lines the fetch itself wrote,
/// and leave out the one of the remote side,
/// which does not always come.
fn sorted_lines_of_the_fetch(text: &str) -> String {
    let mut lines: Vec<&str> = text
        .split('\n')
        .filter(|line| return !line.is_empty() && !line.starts_with(LINE_OF_THE_REMOTE_SIDE))
        .collect();
    lines.sort();
    let mut result: String = lines.join("\n");
    if !result.is_empty() {
        result.push('\n');
    }
    return result;
}

fn status_code(output: &Output) -> i64 {
    return match output.status.code() {
        Some(code) => i64::from(code),
        None => -1,
    };
}

fn accepted_outcome(
    output: &Output,
    fixture: &RepositoryFixture,
    repository_dir: &Path,
) -> Value {
    let git = fixture_git(fixture.folder.as_path());
    let head: String = git_stdout(&git, repository_dir, &["rev-parse", "HEAD"]);
    let tracked_path = repository_dir.join("tracked.txt");
    let tracked_value: Value = if tracked_path.exists() {
        Value::String(fs::read_to_string(&tracked_path).expect("tracked file is readable"))
    } else {
        Value::Null
    };
    return object_value(vec![
        (
            "status",
            Value::Number(serde_json::Number::from(status_code(output))),
        ),
        (
            "stdout",
            Value::String(normalized(
                String::from_utf8_lossy(&output.stdout).as_ref(),
                fixture,
            )),
        ),
        (
            "stderr",
            Value::String(normalized(
                String::from_utf8_lossy(&output.stderr).as_ref(),
                fixture,
            )),
        ),
        ("headEqualsCommit", Value::Bool(head == fixture.commit)),
        ("tracked", tracked_value),
        ("repositoryPresent", Value::Bool(repository_dir.exists())),
    ]);
}

fn rejected_outcome(
    output: &Output,
    fixture: &RepositoryFixture,
    repository_dir: &Path,
) -> Value {
    let code: i64 = status_code(output);
    return object_value(vec![
        ("statusIsZero", Value::Bool(code == 0)),
        ("statusIsOne", Value::Bool(code == 1)),
        ("statusCode", Value::Number(serde_json::Number::from(code))),
        (
            "stdout",
            Value::String(normalized(
                String::from_utf8_lossy(&output.stdout).as_ref(),
                fixture,
            )),
        ),
        (
            "stderr",
            Value::String(sorted_lines_of_the_fetch(
                normalized(String::from_utf8_lossy(&output.stderr).as_ref(), fixture).as_str(),
            )),
        ),
        (
            "trackedExists",
            Value::Bool(repository_dir.join("tracked.txt").exists()),
        ),
        ("repositoryPresent", Value::Bool(repository_dir.exists())),
        (
            "gitDirectoryPresent",
            Value::Bool(repository_dir.join(".git").exists()),
        ),
    ]);
}

#[test]
fn checkout_shell_cases_match_the_committed_fixture() {
    let fixture_file: Value = read_fixture("checkout-script-cases.json");
    let cases: &Vec<Value> = fixture_file["cases"].as_array().expect("cases array");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let accepted: bool = name.starts_with("commitFetchScriptOf:accepted-");
        let rejected: bool = name.starts_with("commitFetchScriptOf:rejected-");
        if !accepted && !rejected {
            continue;
        }
        let mut expected: Value = case["outcome"]["value"].clone();
        if rejected {
            let captured: &str = expected["stderr"].as_str().expect("captured stderr");
            expected["stderr"] = Value::String(sorted_lines_of_the_fetch(captured));
        }
        let scratch = scratch_dir("checkout-shell");
        let fixture: RepositoryFixture =
            make_repository(scratch.path(), Some(FIXTURE_REMOTE_URL), true, true, "main");
        let repository_dir: std::path::PathBuf = fixture.folder.join("machine").join("repository");
        let repository_text: String = repository_dir.to_string_lossy().into_owned();
        let bare_text: String = fixture.bare.to_string_lossy().into_owned();
        let commit: String = if accepted {
            fixture.commit.clone()
        } else {
            let input_commit: &str = case["input"]["commit"].as_str().expect("commit input");
            input_commit.to_string()
        };
        let remote_url: String = format!("file://{bare_text}");
        let script: String = commit_fetch_script_of(
            repository_text.as_str(),
            remote_url.as_str(),
            commit.as_str(),
        );
        let output: Output = run_fixture_program(scratch.path(), "sh", &["-c", script.as_str()]);
        let actual: Value = if accepted {
            accepted_outcome(&output, &fixture, repository_dir.as_path())
        } else {
            rejected_outcome(&output, &fixture, repository_dir.as_path())
        };
        assert_eq!(actual, expected, "{name}");
    }
}

#[test]
fn a_refused_fetch_reads_the_same_with_and_without_the_line_of_the_remote_side() {
    let fetch: &str = "fatal: remote error: upload-pack: not our ref 0000\n";
    let both: String = format!("{LINE_OF_THE_REMOTE_SIDE}not our ref 0000\n{fetch}");
    assert_eq!(sorted_lines_of_the_fetch(both.as_str()), fetch);
    assert_eq!(sorted_lines_of_the_fetch(fetch), fetch);
}
