//! Commit-source planning,
//! head commit and remote name fixture cases against local repositories.

use git_policy_cli_container_tests::rented_commit_published::head_commit_of;
use git_policy_cli_container_tests::rented_commit_remote::remote_name_of;
use git_policy_cli_container_tests::rented_commit_source::commit_source_of;
use serde_json::Value;
use std::path::Path;

use super::fixture_files_environment_and_programs::RepositoryFixture;
use super::fixture_files_environment_and_programs::fixture_git;
use super::fixture_files_environment_and_programs::git_run;
use super::fixture_files_environment_and_programs::make_repository;
use super::fixture_files_environment_and_programs::read_fixture;
use super::fixture_files_environment_and_programs::scratch_dir;
use super::repository_case_values::build_remote_name_repository;
use super::repository_case_values::normalized_expected;
use super::repository_case_values::optional_name;
use super::repository_case_values::push_local_remote;
use super::repository_case_values::refusal;
use super::repository_case_values::source_outcome;
use super::repository_case_values::success;

const FIXTURE_REMOTE_URL: &str = "https://example.invalid/owner/repo.git";

#[test]
fn planning_cases_match_the_committed_fixture() {
    let fixture_file: Value = read_fixture("source-and-remote-cases.json");
    let cases: &Vec<Value> = fixture_file["cases"].as_array().expect("cases array");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let input: &Value = &case["input"];
        let expected: &Value = &case["outcome"];
        let scratch = scratch_dir("repository-planning");
        let root: &Path = scratch.path();
        let git = fixture_git(root);
        let actual: Value;
        let repo_for_expected: RepositoryFixture;
        if name.starts_with("commitSourceOf:") {
            let origin_kind: &str = input["originKind"].as_str().expect("originKind");
            let pushed: bool = input["pushed"].as_bool().expect("pushed");
            let repo: RepositoryFixture = match origin_kind {
                "credentialed-github-shaped-rewritten-to-bare" => make_repository(
                    root,
                    Some("https://user:secret@example.invalid/owner/repo.git?token=secret"),
                    pushed,
                    true,
                    "main",
                ),
                "github-shaped-rewritten-to-bare" => {
                    make_repository(root, Some(FIXTURE_REMOTE_URL), pushed, true, "main")
                }
                "nonexistent-local-file-url" => make_repository(
                    root,
                    Some("file:///nonexistent/rented-remote.git"),
                    pushed,
                    false,
                    "main",
                ),
                "no-remote" => make_repository(root, None, pushed, false, "main"),
                "local-bare-path" => {
                    let created: RepositoryFixture = make_repository(root, None, false, false, "main");
                    push_local_remote(&git, &created);
                    created
                }
                other => panic!("unknown originKind {other}"),
            };
            let root_text: String = repo.checkout.to_string_lossy().into_owned();
            actual = source_outcome(commit_source_of(&git, root_text.as_str()));
            repo_for_expected = repo;
            let normalized: Value = normalized_expected(expected, &repo_for_expected);
            assert_eq!(actual, normalized, "{name}");
            if origin_kind == "credentialed-github-shaped-rewritten-to-bare" {
                let rendered: String = serde_json::to_string(&actual).expect("outcome serializes");
                assert!(!rendered.contains("secret"), "credential must not appear in {name}");
                assert!(!rendered.contains("token"), "token word must not appear in {name}");
            }
            continue;
        }
        if name.starts_with("headCommitOf:") {
            let repo_kind: &str = input["repoKind"].as_str().expect("repoKind");
            let repo: RepositoryFixture = if repo_kind == "empty" {
                let checkout: std::path::PathBuf = root.join("checkout");
                let checkout_text: String = checkout.to_string_lossy().into_owned();
                git_run(
                    &git,
                    root,
                    &["init", "--quiet", "--initial-branch=main", checkout_text.as_str()],
                );
                RepositoryFixture {
                    folder: std::path::PathBuf::from(root),
                    bare: root.join("bare.git"),
                    checkout,
                    commit: String::new(),
                }
            } else {
                make_repository(root, Some(FIXTURE_REMOTE_URL), true, true, "main")
            };
            let root_text: String = repo.checkout.to_string_lossy().into_owned();
            actual = match head_commit_of(&git, root_text.as_str()) {
                Ok(commit) => success(Value::String(commit)),
                Err(error) => refusal(error),
            };
            repo_for_expected = repo;
            assert_eq!(actual, normalized_expected(expected, &repo_for_expected), "{name}");
            continue;
        }
        if name.starts_with("remoteNameOf:") {
            let repo: RepositoryFixture = build_remote_name_repository(root, input);
            let root_text: String = repo.checkout.to_string_lossy().into_owned();
            actual = success(optional_name(remote_name_of(&git, root_text.as_str())));
            repo_for_expected = repo;
            assert_eq!(actual, normalized_expected(expected, &repo_for_expected), "{name}");
            continue;
        }
    }
}
