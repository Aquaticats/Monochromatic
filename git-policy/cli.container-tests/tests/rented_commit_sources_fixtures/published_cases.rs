//! Published commit,
//! branch holding and remote refs fixture cases against local repositories.

use git_policy_cli_container_tests::rented_commit_published::is_published_at_remote_of;
use git_policy_cli_container_tests::rented_commit_published::remote_refs_of;
use git_policy_cli_container_tests::rented_commit_remote::branch_holding_of;
use serde_json::Value;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use super::fixture_files_environment_and_programs::RepositoryFixture;
use super::fixture_files_environment_and_programs::fixture_git;
use super::fixture_files_environment_and_programs::git_run;
use super::fixture_files_environment_and_programs::git_stdout;
use super::fixture_files_environment_and_programs::make_repository;
use super::fixture_files_environment_and_programs::read_fixture;
use super::fixture_files_environment_and_programs::scratch_dir;
use super::fixture_files_environment_and_programs::strings;
use super::repository_case_values::normalized_expected;
use super::repository_case_values::optional_name;
use super::repository_case_values::refs_outcome;
use super::repository_case_values::success;

const FIXTURE_REMOTE_URL: &str = "https://example.invalid/owner/repo.git";

fn branch_holding_case(
    root: &Path,
    input: &Value,
    expected: &Value,
    name: &str,
) {
    let git = fixture_git(root);
    let repo_kind: &str = input["repoKind"].as_str().expect("repoKind");
    let repo: RepositoryFixture = make_repository(root, None, false, false, "main");
    if repo_kind == "detached-on-main" || repo_kind == "detached-and-main-deleted" {
        git_run(
            &git,
            repo.checkout.as_path(),
            &["checkout", "--quiet", "--detach", repo.commit.as_str()],
        );
    }
    if repo_kind == "detached-and-main-deleted" {
        git_run(
            &git,
            repo.checkout.as_path(),
            &["branch", "--delete", "--force", "main"],
        );
    }
    let root_text: String = repo.checkout.to_string_lossy().into_owned();
    let actual: Value = success(optional_name(branch_holding_of(
        &git,
        root_text.as_str(),
        repo.commit.as_str(),
    )));
    assert_eq!(actual, normalized_expected(expected, &repo), "{name}");
}

fn published_case(
    root: &Path,
    input: &Value,
    expected: &Value,
    name: &str,
) {
    let git = fixture_git(root);
    let repo_kind: &str = input["repoKind"].as_str().expect("repoKind");
    let repo: RepositoryFixture =
        make_repository(root, Some(FIXTURE_REMOTE_URL), true, true, "main");
    let root_text: String = repo.checkout.to_string_lossy().into_owned();
    if repo_kind == "remote-tracking-descendant" {
        fs::write(repo.checkout.join("tracked.txt"), "two\n")
            .expect("second tracked text is written");
        git_run(&git, repo.checkout.as_path(), &["add", "--", "tracked.txt"]);
        git_run(
            &git,
            repo.checkout.as_path(),
            &[
                "commit",
                "--quiet",
                "--message",
                "second",
                "--",
                "tracked.txt",
            ],
        );
        let descendant: String = git_stdout(&git, repo.checkout.as_path(), &["rev-parse", "HEAD"]);
        git_run(
            &git,
            repo.checkout.as_path(),
            &["push", "--quiet", "origin", "main"],
        );
        git_run(
            &git,
            repo.checkout.as_path(),
            &["checkout", "--quiet", "--detach", repo.commit.as_str()],
        );
        let mut listed: BTreeSet<String> = BTreeSet::new();
        listed.insert(descendant);
        let published: bool = is_published_at_remote_of(
            &git,
            root_text.as_str(),
            "origin",
            repo.commit.as_str(),
            &listed,
        );
        assert_eq!(
            success(Value::Bool(published)),
            normalized_expected(expected, &repo),
            "{name}"
        );
        return;
    }
    let included: Vec<String> = strings(&input["shasIncluded"]);
    let mut listed: BTreeSet<String> = BTreeSet::new();
    for word in &included {
        if word == "commit" {
            listed.insert(repo.commit.clone());
        } else if word == "zero" {
            listed.insert(String::from("0000000000000000000000000000000000000000"));
        }
    }
    let commit_word: &str =
        if repo_kind == "on-main" && included.len() == 1 && included[0] == "zero" {
            "not-a-hash"
        } else {
            repo.commit.as_str()
        };
    let published: bool =
        is_published_at_remote_of(&git, root_text.as_str(), "origin", commit_word, &listed);
    assert_eq!(
        success(Value::Bool(published)),
        normalized_expected(expected, &repo),
        "{name}"
    );
}

fn remote_refs_case(
    root: &Path,
    input: &Value,
    expected: &Value,
    name: &str,
) {
    let git = fixture_git(root);
    let repo_kind: &str = input["repoKind"].as_str().expect("repoKind");
    let repo: RepositoryFixture = if repo_kind == "nonexistent-local-remote" {
        make_repository(
            root,
            Some("file:///nonexistent/rented-remote.git"),
            false,
            false,
            "main",
        )
    } else {
        make_repository(root, Some(FIXTURE_REMOTE_URL), true, true, "main")
    };
    let root_text: String = repo.checkout.to_string_lossy().into_owned();
    let actual: Value = refs_outcome(remote_refs_of(&git, root_text.as_str(), "origin"));
    assert_eq!(actual, normalized_expected(expected, &repo), "{name}");
}

#[test]
fn published_and_branch_cases_match_the_committed_fixture() {
    let fixture_file: Value = read_fixture("source-and-remote-cases.json");
    let cases: &Vec<Value> = fixture_file["cases"].as_array().expect("cases array");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let input: &Value = &case["input"];
        let expected: &Value = &case["outcome"];
        let scratch = scratch_dir("repository-published");
        let root: &Path = scratch.path();
        if name.starts_with("branchHoldingOf:") {
            branch_holding_case(root, input, expected, name);
        } else if name.starts_with("isPublishedAtRemoteOf:") {
            published_case(root, input, expected, name);
        } else if name.starts_with("remoteRefsOf:") {
            remote_refs_case(root, input, expected, name);
        }
    }
}
