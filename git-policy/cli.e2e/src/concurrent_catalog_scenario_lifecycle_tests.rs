//! What:
//!  Deterministic controls for scenario lifecycle,
//!  skip results,
//!  notes and verdicts.
//! Why:
//!  The runner must match the TypeScript skip matrix and report contract without live services.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('runScenario') with injected runtime and clock
//! ```

#[path = "concurrent_catalog_scenario_lifecycle_failure_tests.rs"]
mod failure_tests;
#[path = "concurrent_catalog_scenario_lifecycle_test_runtime.rs"]
mod fake_runtime;
#[path = "concurrent_catalog_scenario_lifecycle_test_fixtures.rs"]
mod fixtures;

use self::fake_runtime::{
    FakeRuntime,
    TestOptions,
};
use self::fixtures::{
    SteppingClock,
    attempt_observation,
    attempt_record,
    block_on,
    definition_named,
    empty_observation,
    empty_trace,
    real_catalog,
    scratch_work_root,
    skip_matrix_rows,
};
use super::{
    ScenarioHookChecks,
    run_scenario_with_bounds,
};
use crate::commit_invariants_observation::ExpectationObservation;
use crate::commit_shape_trace::CommitShapeTrace;
use crate::concurrent_catalog_scenario_types::{
    NOTE_LENGTH,
    ScenarioDefinition,
    ScenarioGitFit,
    scenario_git_fit,
};
use crate::concurrent_report_ledger::workload_digest;
use crate::concurrent_report_model::{
    ScenarioGroup,
    ScenarioStatus,
};
use crate::seeded_random::{
    SeededRandom,
    derive_seed_from_number,
};
use serde_json::Value;
use std::path::Path;
use std::time::Duration;

/// What:
///  Check every captured skipped row through the real runner.
/// Why:
///  Skip results must have zero duration,
///  no workload,
///  no attempts and no runtime side effects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const row of skipped) expect(await runScenario(...)).toEqual(row.skip);
/// ```
#[test]
fn skip_results_match_captured_matrix_without_side_effects() {
    let catalog: Vec<ScenarioDefinition> = real_catalog();
    let trace: CommitShapeTrace = empty_trace();
    let mut checked: usize = 0;
    for row in skip_matrix_rows() {
        if row["result"].as_str() != Some("skip") {
            assert_eq!(
                scenario_git_fit(
                    definition_named(&catalog, row["scenario"].as_str().expect("name")),
                    row["git"].as_str().expect("git version"),
                ),
                ScenarioGitFit::Runs
            );
            continue;
        }
        checked += 1;
        let runtime = FakeRuntime::new(empty_observation());
        let definition: &ScenarioDefinition =
            definition_named(&catalog, row["scenario"].as_str().expect("name"));
        let git_version: &str = row["git"].as_str().expect("git version");
        let result = block_on(run_scenario_with_bounds(
            &runtime,
            definition,
            git_version,
            0.0,
            Path::new("/unused-work-root"),
            &trace,
            Duration::from_millis(180_000),
            &SteppingClock::new(&[100.0, 999.0]),
        ));
        let expected: &Value = &row["skip"];
        assert_eq!(result.name, expected["name"].as_str().expect("name"));
        assert_eq!(
            result.group,
            serde_json::from_value::<ScenarioGroup>(expected["group"].clone()).expect("group word")
        );
        assert_eq!(
            result.git_version,
            expected["gitVersion"].as_str().expect("version")
        );
        assert_eq!(result.status, ScenarioStatus::Skip);
        assert!(result.violations.is_empty());
        assert_eq!(result.duration_ms, 0.0);
        assert_eq!(result.detail.as_deref(), expected["detail"].as_str());
        assert!(result.attempts.is_empty());
        assert!(result.workload.is_none());
        runtime.update(|state| {
            assert!(
                state.calls.is_empty(),
                "a skipped scenario calls no runtime method"
            );
            assert_eq!(state.kill_calls, 0);
        });
    }
    assert!(checked > 0, "the captured matrix holds skipped rows");
}

/// What:
///  Check the successful lifecycle order,
///  seeded forks,
///  checks handoff and digest result.
/// Why:
///  The runner must mirror the TypeScript lifecycle and report fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = await runScenario({ ... });
/// ```
#[test]
fn successful_lifecycle_records_order_seeds_checks_and_digest() {
    let runtime = FakeRuntime::new(empty_observation());
    let attempt = attempt_record("ok", 0.0, false, "");
    let expectation = ExpectationObservation {
        name: String::from("all-commits-succeed"),
        holds: true,
        detail: String::new(),
    };
    runtime.update(|state| {
        state.options = TestOptions {
            editor_trailer: true,
            after_commit_records: false,
            signing: true,
        };
        state.workload_attempts = vec![attempt.clone()];
        state.workload_expectations = vec![expectation.clone()];
    });
    let work_root = scratch_work_root();
    let catalog: Vec<ScenarioDefinition> = real_catalog();
    let definition: &ScenarioDefinition = definition_named(&catalog, "baseline-amend");
    let trace: CommitShapeTrace = empty_trace();
    let result = block_on(run_scenario_with_bounds(
        &runtime,
        definition,
        "2.56.1",
        42.0,
        work_root.path(),
        &trace,
        Duration::from_millis(180_000),
        &SteppingClock::new(&[100.0, 250.0]),
    ));
    assert_eq!(result.status, ScenarioStatus::Pass);
    assert!(result.violations.is_empty());
    assert!(result.detail.is_none());
    assert_eq!(result.duration_ms, 150.0);
    assert_eq!(
        result.workload,
        Some(workload_digest(std::slice::from_ref(&attempt)))
    );
    assert!(result.attempts.is_empty());
    let root_seed: u32 = derive_seed_from_number(42.0, String::from("baseline-amend@2.56.1"));
    let root_random: SeededRandom = SeededRandom::new(root_seed);
    let expected_repository_seed: f64 = root_random.fork("repository").seed();
    let expected_workload_seed: f64 = root_random.fork("workload").seed();
    runtime.update(|state| {
        assert_eq!(
            state.calls,
            vec![
                String::from("repository_options"),
                String::from("start_service"),
                String::from("create_repository"),
                String::from("run_workload"),
                String::from("ensure_service_running"),
                String::from("observe_run"),
                String::from("stop_service"),
            ]
        );
        assert_eq!(state.kill_calls, 0);
        assert!(state.stopped);
        assert_eq!(state.repository_random_seed, Some(expected_repository_seed));
        assert_eq!(state.workload_random_seed, Some(expected_workload_seed));
        assert_eq!(
            state.observed_checks,
            Some(ScenarioHookChecks {
                editor_trailer: true,
                after_commit_records: false,
                signature: true,
            })
        );
        assert_eq!(state.observed_expectations, vec![expectation.clone()]);
        assert_eq!(state.observed_ledger_attempts, 1);
        assert_eq!(
            state.started_root,
            Some(work_root.path().join("2.56.1").join("baseline-amend"))
        );
    });
    assert!(
        work_root
            .path()
            .join("2.56.1")
            .join("baseline-amend")
            .is_dir()
    );
}

/// What:
///  Check failed attempts produce flattened,
///  bounded notes only when not killed.
/// Why:
///  The report prints the first diagnostic for failed attempts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// attempts.map(a => ({ label, exitCode, killed, note? }))
/// ```
#[test]
fn failed_attempt_notes_flatten_and_truncate_while_killed_have_none() {
    let mut observation = empty_observation();
    observation.attempts = vec![
        attempt_observation("failed", 1, false),
        attempt_observation("long", 1, false),
        attempt_observation("killed", -1, true),
    ];
    observation.expectations = vec![ExpectationObservation {
        name: String::from("all-commits-succeed"),
        holds: false,
        detail: String::from("failed as designed"),
    }];
    let long_stderr: String = format!("{}tail", "a".repeat(NOTE_LENGTH + 4));
    let runtime = FakeRuntime::new(observation);
    runtime.update(|state| {
        state.workload_attempts = vec![
            attempt_record("failed", 1.0, false, "first\nsecond\n"),
            attempt_record("long", 1.0, false, long_stderr.as_str()),
            attempt_record("killed", -1.0, true, "killed stderr"),
        ];
    });
    let work_root = scratch_work_root();
    let catalog: Vec<ScenarioDefinition> = real_catalog();
    let result = block_on(run_scenario_with_bounds(
        &runtime,
        definition_named(&catalog, "baseline-amend"),
        "2.56.1",
        1.0,
        work_root.path(),
        &empty_trace(),
        Duration::from_millis(180_000),
        &SteppingClock::new(&[1.0, 3.0]),
    ));
    assert_eq!(result.status, ScenarioStatus::Fail);
    assert!(!result.violations.is_empty());
    assert!(result.detail.is_none());
    assert_eq!(result.attempts.len(), 3);
    assert_eq!(result.attempts[0].note.as_deref(), Some("first | second"));
    assert_eq!(result.attempts[1].note, Some("a".repeat(NOTE_LENGTH)));
    assert!(result.attempts[2].note.is_none());
}

/// What:
///  Check positive-control and ordinary failure verdicts.
/// Why:
///  The runner applies the shared judge to checker violations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// status: verdict.passed ? 'pass' : 'fail'
/// ```
#[test]
fn verdict_inverts_for_positive_control_and_keeps_ordinary_failure() {
    let mut observation = empty_observation();
    observation.expectations = vec![ExpectationObservation {
        name: String::from("planted-x"),
        holds: false,
        detail: String::from("d"),
    }];
    let work_root = scratch_work_root();
    let catalog: Vec<ScenarioDefinition> = real_catalog();
    let mut positive: ScenarioDefinition =
        definition_named(&catalog, "baseline-checker-positive-control").clone();
    positive.expected_violations = Some(vec![String::from("planted-x")]);
    let positive_result = block_on(run_scenario_with_bounds(
        &FakeRuntime::new(observation.clone()),
        &positive,
        "2.56.1",
        0.0,
        work_root.path(),
        &empty_trace(),
        Duration::from_millis(180_000),
        &SteppingClock::new(&[1.0, 2.0]),
    ));
    assert_eq!(positive_result.status, ScenarioStatus::Pass);
    assert!(positive_result.violations.is_empty());
    assert_eq!(
        positive_result.detail.as_deref(),
        Some("detected planted violations: planted-x")
    );
    let ordinary: ScenarioDefinition = definition_named(&catalog, "baseline-amend").clone();
    let ordinary_result = block_on(run_scenario_with_bounds(
        &FakeRuntime::new(observation),
        &ordinary,
        "2.56.1",
        0.0,
        work_root.path(),
        &empty_trace(),
        Duration::from_millis(180_000),
        &SteppingClock::new(&[1.0, 2.0]),
    ));
    assert_eq!(ordinary_result.status, ScenarioStatus::Fail);
    assert_eq!(ordinary_result.violations.len(), 1);
    assert_eq!(ordinary_result.violations[0].invariant, "planted-x");
    assert!(ordinary_result.detail.is_none());
}
