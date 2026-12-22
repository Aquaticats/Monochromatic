//! What:
//!  Captured-case controls for the amend base setup commit.
//! Why:
//!  The token-free base commit,
//!  returned commit ID,
//!  upstream push and a rejected missing tracked path must match TypeScript.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const base = await commitAmendBase({ context, path: 'amend.txt' });
//! ```

/// Import the ported amend base function.
/// What:
///     `commit_amend_base` writes synthesized bytes and commits them with real Git.
/// Why:
///     Tests call the production function with captured inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commitAmendBase } from './scenario-setup-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_report_ledger::create_ledger;
use git_policy_cli_e2e::scenario_preparation_amend_base::commit_amend_base;
use git_policy_cli_e2e::seeded_random::SeededRandom;

/// Import the shared fixture and stand-in helpers.
/// What:
///     They build disposable repositories,
///     record commands and compare normalized facts.
/// Why:
///     Every amend case uses the same captured shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as harness from './harness.ts';
/// ```
use super::git_fixtures::{
    committed_text,
    fresh_root,
    initialize_repository,
    normalize_text,
    real_git_program,
    tracked_files,
    worktree_text,
};
use super::records::failure_outcome;
use super::repository::repository_at;
use super::setup_fixtures::{
    assert_invocations,
    assert_ledger,
    commit_message,
    fixture,
    files_of,
    head,
    parent_head,
    remote_head,
    string_list,
};
use super::stand_ins::{
    FixedOutcomeRunner,
    RecordingRunner,
};
use serde_json::Value;

/// What:
///  Replay every captured amend base case.
/// Why:
///  Covers the token-free base commit,
///  returned commit ID,
///  upstream push and a rejected missing tracked path.
#[tokio::test(flavor = "multi_thread")]
async fn commit_amend_base_cases_match_captured_corpus() {
    let root_fixture: Value = fixture();
    let cases = root_fixture["commitAmendBase"]["cases"]
        .as_array()
        .expect("amend base cases are a list");
    for case in cases {
        let name = case["name"].as_str().expect("an amend case has a name");
        let scratch = fresh_root("scenario-preparation-amend-");
        let root = scratch.path();
        let initial_files = files_of(&case["initialFiles"]);
        initialize_repository(root, &initial_files).await;
        let expected: &Value = &case["expected"];
        let path = case["path"].as_str().expect("an amend case names a path");
        let mut ledger = create_ledger();
        let random = SeededRandom::new(
            u32::try_from(
                case["randomSeed"]
                    .as_u64()
                    .expect("an amend case has a seed"),
            )
            .expect("the captured seed fits u32"),
        );
        if let Some(before) = expected["headBefore"].as_str() {
            assert_eq!(head(root).await, before, "{name} headBefore");
        }
        if expected["ok"].as_bool().expect("a case names ok") {
            let repository = repository_at(root, real_git_program());
            let runner = RecordingRunner::new();
            let returned = commit_amend_base(
                &runner,
                &repository,
                &mut ledger,
                &random,
                path,
            )
            .await
            .expect("the captured amend base succeeds");
            assert_eq!(
                returned,
                expected["returned"].as_str().expect("returned"),
                "{name} returned"
            );
            assert_ledger(name, &ledger, expected);
            assert_invocations(
                name,
                runner.normalized_invocations(root),
                expected,
            );
            assert_eq!(
                head(root).await,
                expected["headAfter"].as_str().expect("headAfter"),
                "{name} head"
            );
            assert_eq!(
                parent_head(root).await,
                expected["parentHead"].as_str().expect("parentHead"),
                "{name} parent"
            );
            assert_eq!(
                remote_head(root).await,
                expected["remoteHead"].as_str().expect("remoteHead"),
                "{name} remote"
            );
            assert_eq!(
                commit_message(root).await,
                expected["commitMessage"].as_str().expect("commitMessage"),
                "{name} message"
            );
            assert_eq!(
                tracked_files(root).await,
                string_list(&expected["trackedFiles"]),
                "{name} tracked"
            );
            for file in expected["files"].as_array().expect("expected files") {
                let file_path = file["path"].as_str().expect("a file path");
                assert_eq!(
                    committed_text(root, file_path).await,
                    file["text"].as_str().expect("file text"),
                    "{name} committed {file_path}"
                );
                if let Some(worktree) = file["worktreeText"].as_str() {
                    assert_eq!(
                        worktree_text(root, file_path),
                        worktree,
                        "{name} worktree {file_path}"
                    );
                }
            }
        } else {
            let message = expected["error"]["message"]
                .as_str()
                .expect("error message");
            let runner = FixedOutcomeRunner::new(failure_outcome(message));
            let repository = repository_at(root, root.join("tools").join("git"));
            let result = commit_amend_base(
                &runner,
                &repository,
                &mut ledger,
                &random,
                path,
            )
            .await;
            let error = result.expect_err("the captured amend rejection fails");
            assert_eq!(normalize_text(root, error.as_str()), message, "{name} error");
            assert_ledger(name, &ledger, expected);
            assert_invocations(
                name,
                runner.normalized_invocations(root),
                expected,
            );
            assert_eq!(
                head(root).await,
                expected["headAfter"].as_str().expect("headAfter"),
                "{name} head unchanged"
            );
            assert_eq!(
                tracked_files(root).await,
                string_list(&expected["trackedFiles"]),
                "{name} tracked"
            );
            for file in expected["files"].as_array().expect("expected files") {
                let file_path = file["path"].as_str().expect("a file path");
                assert_eq!(
                    worktree_text(root, file_path),
                    file["text"].as_str().expect("file text"),
                    "{name} file {file_path}"
                );
            }
        }
    }
}
