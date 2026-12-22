//! What:
//!  Captured-case controls for partial staging.
//! Why:
//!  Exact staged index bytes,
//!  the unstaged tail,
//!  the auxiliary wrapper record and a failing wrapper command state must match TypeScript.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await stagePartially({ context, path: 'partial.txt' });
//! ```

/// Import the ported partial staging function.
/// What:
///     `stage_partially` stages synthesized bytes and writes a different worktree tail.
/// Why:
///     Tests call the production function with captured inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stagePartially } from './scenario-setup-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_report_ledger::create_ledger;
use git_policy_cli_e2e::scenario_preparation_partial_staging::stage_partially;
use git_policy_cli_e2e::seeded_random::SeededRandom;

/// Import the shared fixture and stand-in helpers.
/// What:
///     They build disposable repositories,
///     record process specs and compare normalized facts.
/// Why:
///     Every partial staging case uses the same captured shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as harness from './harness.ts';
/// ```
use super::git_fixtures::{
    committed_text,
    fresh_root,
    initialize_repository,
    real_git_program,
    staged_text,
    tracked_files,
    worktree_text,
};
use super::repository::{
    create_layout,
    repository_at,
};
use super::setup_fixtures::{
    assert_invocations,
    assert_ledger,
    expected_ledger,
    fixture,
    files_of,
    string_list,
};
use super::stand_ins::RecordingProcess;
use serde_json::Value;

/// What:
///  Replay every captured partial staging case.
/// Why:
///  Covers exact staged index bytes,
///  the unstaged tail,
///  the auxiliary wrapper record and a failing wrapper command state.
#[tokio::test(flavor = "multi_thread")]
async fn stage_partially_cases_match_captured_corpus() {
    let root_fixture: Value = fixture();
    let cases = root_fixture["stagePartially"]["cases"]
        .as_array()
        .expect("partial staging cases are a list");
    for case in cases {
        let name = case["name"].as_str().expect("a staging case has a name");
        let scratch = fresh_root("scenario-preparation-stage-");
        let root = scratch.path();
        let kind = case["repositoryKind"]
            .as_str()
            .expect("a staging case names its repository kind");
        let initial_files = files_of(&case["initialFiles"]);
        if kind == "git" {
            initialize_repository(root, &initial_files).await;
        } else {
            create_layout(root);
        }
        let expected: &Value = &case["expected"];
        let path = case["path"].as_str().expect("a staging case names a path");
        let mut ledger = create_ledger();
        let random = SeededRandom::new(
            u32::try_from(
                case["randomSeed"]
                    .as_u64()
                    .expect("a staging case has a seed"),
            )
            .expect("the captured seed fits u32"),
        );
        let process = if kind == "git" {
            RecordingProcess::real()
        } else {
            let parsed = expected_ledger(expected);
            let outcome = parsed
                .auxiliaries
                .first()
                .expect("the failing wrapper case has an auxiliary")
                .outcome
                .clone();
            RecordingProcess::fixed(outcome)
        };
        let repository = repository_at(root, real_git_program());
        let result = stage_partially(
            &process,
            &repository,
            &mut ledger,
            &random,
            path,
        )
        .await;
        assert!(result.is_ok(), "{name}: {result:?}");
        assert_ledger(name, &ledger, expected);
        assert_invocations(
            name,
            process.normalized_invocations(root),
            expected,
        );
        assert_eq!(
            worktree_text(root, path),
            expected["worktreeText"].as_str().expect("worktreeText"),
            "{name} worktree"
        );
        if kind == "git" {
            assert_eq!(
                staged_text(root, path).await,
                expected["stagedText"].as_str().expect("stagedText"),
                "{name} staged bytes"
            );
            assert_eq!(
                committed_text(root, path).await,
                expected["committedText"].as_str().expect("committedText"),
                "{name} committed bytes"
            );
            assert_eq!(
                tracked_files(root).await,
                string_list(&expected["trackedFiles"]),
                "{name} tracked"
            );
        }
    }
}
