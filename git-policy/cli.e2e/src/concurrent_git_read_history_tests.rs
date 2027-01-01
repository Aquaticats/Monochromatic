//! What:
//!  Captured-fixture controls for real-Git history,
//!  tree,
//!  ancestry,
//!  chain,
//!  merge and landed reads.
//! Why:
//!  The TypeScript fixtures pin flags,
//!  byte semantics,
//!  commit ordering and rejection paths against a deterministic repository recipe.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // git-read-fixture, landed-commit-fixture and stateOf fixture cases
//! ```

use crate::concurrent_git_read_history::{
    HistoryCommit,
    MergeOutcome,
    changed_paths,
    first_parent_chain,
    is_ancestor,
    merge_onto,
    read_history,
    tree_bytes,
};
use crate::concurrent_git_read_landed_commit::landed_commit;
use crate::concurrent_git_read_target::WatchedRealGitRunner;
use crate::concurrent_git_read_test_repository::{
    TestRepository,
    bytes_field,
    git_read_fixture,
};
use crate::concurrent_git_read_test_repository_recipe::materialize_test_repository;
use crate::concurrent_report_ledger_model::{
    AttemptMode,
    AttemptRecord,
    ProcessOutcome,
};
use git_policy_cli_container_tests::git_not_a_repository_sentence::normalize_git_not_a_repository_sentence;
use serde_json::Value;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Return the crate build directory for disposable fixture folders.
/// Why:
///  Fixture scratch lives under the build directory rather than the system temporary folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(manifestDir, 'target')
/// ```
fn build_directory() -> PathBuf {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(parent.as_path()).expect("the build directory is created");
    return parent;
}

/// What:
///  Return a scratch parent outside the repository checkout when one is available.
/// Why:
///  Real Git's not-a-repository message depends on whether discovery reaches a parent repository;
///  the captured fixture ran outside one,
///  so the test repository stays under the user's scratch tree instead of inside this checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(process.env.HOME, 'temp', 'agent')
/// ```
fn scratch_base() -> PathBuf {
    if let Some(home) = std::env::var_os("HOME") {
        let base: PathBuf = PathBuf::from(home).join("temp").join("agent");
        if fs::create_dir_all(base.as_path()).is_ok() {
            return base;
        }
    }
    return build_directory();
}

/// What:
///  Build an attempt record carrying one token for landed lookup inputs.
/// Why:
///  `landedCommit` reads only the attempt token from the shared ledger model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { token, ... }
/// ```
fn attempt_with_token(token: &str) -> AttemptRecord {
    return AttemptRecord {
        label: String::new(),
        token: token.to_owned(),
        mode: AttemptMode::Explicit,
        selected_paths: Vec::new(),
        captured: Vec::new(),
        started_at: 0.0,
        head_before: String::new(),
        expected_branch: String::new(),
        outcome: ProcessOutcome {
            exit_code: 0.0,
            signal: None,
            stdout: String::new(),
            stderr: String::new(),
            duration_ms: 0.0,
        },
        killed: false,
        requires_remote: false,
    };
}

/// What:
///  Return a case's optional missing-Git target path.
/// Why:
///  One rejection case runs an absent executable from the fixture root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// realGit === undefined ? undefined : join(root, realGit)
/// ```
fn missing_git_for(
    case: &Value,
    repository: &TestRepository,
) -> Option<PathBuf> {
    if case.get("realGit").and_then(Value::as_str).is_some() {
        return Some(repository.missing_git.clone());
    }
    return None;
}

/// What:
///  Compare one rejected call's normalized error text with the captured expectation.
/// Why:
///  Boundary errors are strings,
///  so the test pins their exact command line,
///  exit code and Git stderr after path normalization.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(error.message).toBe(expected.message)
/// ```
fn assert_rejected(
    repository: &TestRepository,
    result: Result<impl std::fmt::Debug, String>,
    expected: &Value,
    name: &str,
) {
    let error: String = match result {
        Ok(value) => panic!("{name}: expected rejection but got {value:?}"),
        Err(message) => message,
    };
    let normalized: String = repository.normalize_text(error.as_str());
    let expected_message: &str = expected["message"]
        .as_str()
        .expect("an error message is text");
    assert_eq!(
        normalize_git_not_a_repository_sentence(normalized.as_str()),
        normalize_git_not_a_repository_sentence(expected_message),
        "{name}"
    );
}

/// What:
///  Check every captured read case against a real materialized fixture repository.
/// Why:
///  Real Git must produce the same history,
///  bytes,
///  ancestry,
///  paths,
///  chains,
///  merges,
///  token lookups and rejections as the TypeScript capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // run every git-read-cases.json case
/// ```
#[tokio::test]
async fn git_read_cases_match_captured_fixture() {
    let root: Value = git_read_fixture();
    let repository: TestRepository =
        materialize_test_repository(&root["repository"], &scratch_base())
            .await
            .expect("the fixture repository materializes");
    let cases: &Value = &root["cases"];
    let history: Vec<HistoryCommit> =
        read_history(&WatchedRealGitRunner, &repository.target_for("main", None))
            .await
            .expect("the main repository history reads");
    for test_case in cases["readHistory"]
        .as_array()
        .expect("readHistory is a list")
    {
        let name: &str = test_case["name"].as_str().expect("case has a name");
        let worktree: &str = test_case["worktree"]
            .as_str()
            .expect("case names a worktree");
        let target = repository.target_for(worktree, None);
        let result = read_history(&WatchedRealGitRunner, &target).await;
        if let Some(expected) = test_case.get("expectedError") {
            assert_rejected(&repository, result, expected, name);
            continue;
        }
        let mut normalized: Vec<HistoryCommit> = Vec::new();
        for commit in result.expect("history reads") {
            normalized.push(HistoryCommit {
                oid: repository.token_of_oid(commit.oid.as_str()),
                parent: commit
                    .parent
                    .map(|value| return repository.token_of_oid(value.as_str())),
                message: commit.message,
            });
        }
        let expected: Vec<HistoryCommit> =
            serde_json::from_value(test_case["expected"].clone()).expect("expected history parses");
        assert_eq!(normalized, expected, "{name}");
    }
    for test_case in cases["treeBytes"].as_array().expect("treeBytes is a list") {
        let name: &str = test_case["name"].as_str().expect("case has a name");
        let worktree: &str = test_case["worktree"]
            .as_str()
            .expect("case names a worktree");
        let missing_git: Option<PathBuf> = missing_git_for(test_case, &repository);
        let target = repository.target_for(worktree, missing_git.as_deref());
        let commit_raw: &str = test_case["commit"].as_str().expect("case names a commit");
        let commit: String = repository.resolve_commit(commit_raw);
        let path: &str = test_case["path"].as_str().expect("case names a path");
        let result = tree_bytes(&WatchedRealGitRunner, &target, commit.as_str(), path).await;
        if let Some(expected) = test_case.get("expectedError") {
            assert_rejected(&repository, result, expected, name);
            continue;
        }
        let kind: &str = test_case["expected"]["kind"]
            .as_str()
            .expect("expected kind is text");
        if kind == "absent" {
            assert!(result.expect("tree read").is_none(), "{name}");
            continue;
        }
        let bytes: Vec<u8> = bytes_field(&test_case["expected"]["bytes"]);
        let actual = result.expect("tree read").expect("tree bytes are present");
        assert_eq!(actual.as_slice(), bytes.as_slice(), "{name}");
    }
    for test_case in cases["isAncestor"]
        .as_array()
        .expect("isAncestor is a list")
    {
        let name: &str = test_case["name"].as_str().expect("case has a name");
        let worktree: &str = test_case["worktree"]
            .as_str()
            .expect("case names a worktree");
        let missing_git: Option<PathBuf> = missing_git_for(test_case, &repository);
        let target = repository.target_for(worktree, missing_git.as_deref());
        let git_dir_path: Option<PathBuf> = test_case
            .get("gitDir")
            .and_then(Value::as_str)
            .map(|relative| return repository.root.join(relative));
        let oid_text: &str = test_case["oid"].as_str().expect("case names an oid");
        let oid: String = repository.resolve_commit(oid_text);
        let reference: &str = test_case["ref"].as_str().expect("case names a ref");
        let result = is_ancestor(
            &WatchedRealGitRunner,
            &target,
            git_dir_path.as_deref(),
            oid.as_str(),
            reference,
        )
        .await;
        if let Some(expected) = test_case.get("expectedError") {
            assert_rejected(&repository, result, expected, name);
            continue;
        }
        let expected: bool = test_case["expected"]
            .as_bool()
            .expect("expected answer is a boolean");
        assert_eq!(result.expect("ancestry reads"), expected, "{name}");
    }
    for test_case in cases["changedPaths"]
        .as_array()
        .expect("changedPaths is a list")
    {
        let name: &str = test_case["name"].as_str().expect("case has a name");
        let target = repository.target_for("main", None);
        let commit_text: &str = test_case["commit"].as_str().expect("case names a commit");
        let oid: String = repository.resolve_commit(commit_text);
        let commit: HistoryCommit = match history.iter().find(|item| return item.oid == oid) {
            Some(found) => found.clone(),
            None => HistoryCommit {
                oid,
                parent: None,
                message: String::new(),
            },
        };
        let result = changed_paths(&WatchedRealGitRunner, &target, &commit).await;
        if let Some(expected) = test_case.get("expectedError") {
            assert_rejected(&repository, result, expected, name);
            continue;
        }
        let expected: Vec<String> =
            serde_json::from_value(test_case["expected"].clone()).expect("expected paths parse");
        assert_eq!(result.expect("changed paths read"), expected, "{name}");
    }
    for test_case in cases["firstParentChain"]
        .as_array()
        .expect("firstParentChain is a list")
    {
        let name: &str = test_case["name"].as_str().expect("case has a name");
        let target = repository.target_for("main", None);
        let newest: String =
            repository.resolve_commit(test_case["newest"].as_str().expect("newest is text"));
        let oldest: String =
            repository.resolve_commit(test_case["oldest"].as_str().expect("oldest is text"));
        let result = first_parent_chain(
            &WatchedRealGitRunner,
            &target,
            newest.as_str(),
            oldest.as_str(),
        )
        .await;
        if let Some(expected) = test_case.get("expectedError") {
            assert_rejected(&repository, result, expected, name);
            continue;
        }
        let chain: Vec<String> = result
            .expect("first parent chain reads")
            .into_iter()
            .map(|oid| return repository.token_of_oid(oid.as_str()))
            .collect();
        let expected: Vec<String> =
            serde_json::from_value(test_case["expected"].clone()).expect("expected chain parses");
        assert_eq!(chain, expected, "{name}");
    }
    for test_case in cases["mergeOnto"].as_array().expect("mergeOnto is a list") {
        let name: &str = test_case["name"].as_str().expect("case has a name");
        let target = repository.target_for("main", None);
        let current: Vec<u8> = bytes_field(&test_case["current"]);
        let base: Vec<u8> = bytes_field(&test_case["base"]);
        let other: Vec<u8> = bytes_field(&test_case["other"]);
        let actual = merge_onto(
            &WatchedRealGitRunner,
            &target,
            current.as_slice(),
            base.as_slice(),
            other.as_slice(),
        )
        .await
        .expect("merge runs");
        let kind: &str = test_case["expected"]["kind"]
            .as_str()
            .expect("merge kind is text");
        let expected = if kind == "conflict" {
            MergeOutcome::Conflict
        } else {
            MergeOutcome::Merged(bytes_field(&test_case["expected"]["bytes"]))
        };
        assert_eq!(actual, expected, "{name}");
    }
    for test_case in cases["landedCommit"]
        .as_array()
        .expect("landedCommit is a list")
    {
        let name: &str = test_case["name"].as_str().expect("case has a name");
        let worktree: &str = test_case["worktree"]
            .as_str()
            .expect("case names a worktree");
        let target = repository.target_for(worktree, None);
        let token: &str = test_case["token"].as_str().expect("token is text");
        let attempt: AttemptRecord = attempt_with_token(token);
        let result = landed_commit(&WatchedRealGitRunner, &target, &attempt).await;
        if let Some(expected) = test_case.get("expectedError") {
            assert_rejected(&repository, result, expected, name);
            continue;
        }
        let actual: String =
            repository.normalize_text(result.expect("landed lookup reads").as_str());
        let expected: &str = test_case["expected"]
            .as_str()
            .expect("expected landed text is text");
        assert_eq!(actual, expected, "{name}");
    }
}
