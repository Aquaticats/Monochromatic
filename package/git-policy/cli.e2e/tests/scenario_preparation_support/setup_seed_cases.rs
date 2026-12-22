//! What:
//!  Captured-case controls for trace seed setup commits.
//! Why:
//!  Empty seeds,
//!  exact staged and committed seed bytes,
//!  hook event selection,
//!  the upstream push and a rejected Git command state must match TypeScript.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await seedTracePaths({ context, seeds });
//! ```

/// Import the ported trace seeding function.
/// What:
///     `seed_trace_paths` writes synthesized seed bytes and seeds real Git history.
/// Why:
///     Tests call the production function with captured inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { seedTracePaths } from './scenario-setup-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_report_ledger::create_ledger;
use git_policy_cli_e2e::scenario_preparation_trace_seeding::seed_trace_paths;
use git_policy_cli_e2e::seeded_random::SeededRandom;

/// Import the shared fixture and stand-in helpers.
/// What:
///     They build disposable repositories,
///     record commands and compare normalized facts.
/// Why:
///     Every seed case uses the same captured shape.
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
use super::repository::{
    create_layout,
    repository_at,
};
use super::setup_fixtures::{
    assert_invocations,
    assert_ledger,
    commit_message,
    fixture,
    files_of,
    head,
    parent_head,
    remote_head,
    seeds_of,
    string_list,
};
use super::stand_ins::{
    FixedOutcomeRunner,
    RecordingRunner,
};
use serde_json::Value;

/// What:
///  Replay every captured seed trace paths case.
/// Why:
///  Covers empty seeds,
///  exact staged and committed bytes,
///  hook event selection,
///  the upstream push and a rejected Git command state.
#[tokio::test(flavor = "multi_thread")]
async fn seed_trace_paths_cases_match_captured_corpus() {
    let root_fixture: Value = fixture();
    let cases = root_fixture["seedTracePaths"]["cases"]
        .as_array()
        .expect("seed trace cases are a list");
    for case in cases {
        let name = case["name"].as_str().expect("a seed case has a name");
        let scratch = fresh_root("scenario-preparation-seed-");
        let root = scratch.path();
        let initial_files = files_of(&case["initialFiles"]);
        let kind = case["repositoryKind"]
            .as_str()
            .expect("a seed case names its repository kind");
        if kind == "git" {
            initialize_repository(root, &initial_files).await;
        } else {
            create_layout(root);
        }
        let expected: &Value = &case["expected"];
        let mut ledger = create_ledger();
        let random = SeededRandom::new(
            u32::try_from(
                case["randomSeed"]
                    .as_u64()
                    .expect("a seed case has a seed"),
            )
            .expect("the captured seed fits u32"),
        );
        let seeds = seeds_of(case);
        if let Some(before) = expected["headBefore"].as_str() {
            assert_eq!(head(root).await, before, "{name} headBefore");
        }
        if expected["ok"].as_bool().expect("a case names ok") {
            let repository = repository_at(root, real_git_program());
            let runner = RecordingRunner::new();
            let outcome = seed_trace_paths(
                &runner,
                &repository,
                &mut ledger,
                &random,
                &seeds,
            )
            .await;
            assert!(outcome.is_ok(), "{name}: {outcome:?}");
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
            if let Some(parent) = expected["parentHead"].as_str() {
                assert_eq!(parent_head(root).await, parent, "{name} parent");
            }
            assert_eq!(
                remote_head(root).await,
                expected["remoteHead"].as_str().expect("remoteHead"),
                "{name} remote"
            );
            if let Some(message) = expected["commitMessage"].as_str() {
                assert_eq!(
                    commit_message(root).await,
                    message,
                    "{name} message"
                );
            }
            assert_eq!(
                tracked_files(root).await,
                string_list(&expected["trackedFiles"]),
                "{name} tracked"
            );
            for file in expected["files"].as_array().expect("expected files") {
                let path = file["path"].as_str().expect("a file path");
                assert_eq!(
                    committed_text(root, path).await,
                    file["text"].as_str().expect("file text"),
                    "{name} committed {path}"
                );
                if let Some(worktree) = file["worktreeText"].as_str() {
                    assert_eq!(
                        worktree_text(root, path),
                        worktree,
                        "{name} worktree {path}"
                    );
                }
            }
        } else {
            let message = expected["error"]["message"]
                .as_str()
                .expect("error message");
            let runner = FixedOutcomeRunner::new(failure_outcome(message));
            let repository = repository_at(root, root.join("tools").join("git"));
            let result = seed_trace_paths(
                &runner,
                &repository,
                &mut ledger,
                &random,
                &seeds,
            )
            .await;
            let error = result.expect_err("the captured seed rejection fails");
            assert_eq!(normalize_text(root, error.as_str()), message, "{name} error");
            assert_ledger(name, &ledger, expected);
            assert_invocations(
                name,
                runner.normalized_invocations(root),
                expected,
            );
            for file in expected["files"].as_array().expect("expected files") {
                let path = file["path"].as_str().expect("a file path");
                assert_eq!(
                    worktree_text(root, path),
                    file["text"].as_str().expect("file text"),
                    "{name} file {path}"
                );
            }
        }
    }
}
