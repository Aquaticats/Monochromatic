//! What:
//!  Captured workload controls for the editors and hooks baseline scenarios.
//! Why:
//!  Every success case,
//!  failure control and rejection path is replayed against the committed TypeScript oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // captured scenario workloads, ledgers, invocations and files
//! ```

/// Import the public workload entry point.
/// What:
///     `run` dispatches the captured scenario workload.
/// Why:
///     The tests exercise the same API the catalog runner will call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// definition.run(context)
/// ```
use super::run;
/// Import the typed workload fixture readers.
/// What:
///     The fixture reader returns every captured workload case.
/// Why:
///     Tests classify success cases,
///     failure controls and rejections from that one document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = JSON.parse(readFile(...));
/// ```
use super::workload_editors_and_hooks_fixture::{
    FixtureMetadata,
    WorkloadCase,
    workload_fixture,
};
/// Import the scenario name constants.
/// What:
///     They are the exact names accepted by the module.
/// Why:
///     The tests assert the captured scenario coverage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // five scenario names
/// ```
use super::workload_editors_and_hooks_scenario_names::CHECKER_POSITIVE_CONTROL_SCENARIO;
/// Import the native fake process.
/// What:
///     `WorkloadFakeProcess` mirrors the inert captured stand-in behavior.
/// Why:
///     Tests avoid Node and shell fixture programs and run deterministically.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // inert Node stand-ins
/// ```
use super::workload_editors_and_hooks_test_fake_process::WorkloadFakeProcess;
/// Import the parsed saved report model for live comparisons.
/// What:
///     `SavedReportRow` and `parse_saved_report` read the committed current-service reports.
/// Why:
///     The captured workloads are compared with the live TypeScript suite rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report = JSON.parse(readFileSync('fixtures/concurrent-commit-suite/current-service/seed-0.json'));
/// ```
use super::workload_editors_and_hooks_test_fixture_support::{
    create_directories,
    environments_for,
    repository_for,
    work_records,
    worktree_files,
};
/// Import the scenario context,
/// trace and generators.
/// What:
///     `ScenarioContext` carries the workload inputs,
/// `CommitShapeTrace` is the empty trace,
/// `SeededRandom` and `derive_seed_from_number` derive the exact forks.
/// Why:
///     The captured fixture pins these exact fork derivations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const random = createSeededRandom(deriveSeed({ seed, label: `${scenario}@${gitVersion}` })).fork('workload');
/// ```
use crate::commit_shape_trace::CommitShapeTrace;
use crate::concurrent_catalog_scenario_types::{
    Expectations,
    ScenarioContext,
};
/// Import the ledger and repository records.
/// What:
///     `create_ledger` starts a fresh ledger,
/// `RepositoryOptions` fills the repository record and `ScenarioRepository` is the live shape.
/// Why:
///     The tests build the same repository and context the catalog runner supplies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ledger = createLedger(); const repository = { ... };
/// ```
use crate::concurrent_report_ledger::{
    WorkloadLedger,
    create_ledger,
    workload_digest,
};
use crate::concurrent_report_ledger_model::CapturedBytes;
use crate::concurrent_repository_model::ScenarioRepository;
/// Import the fixture snapshot normalization and temporary root helpers.
/// What:
///     `ExpectedSnapshot`,
///     `ExpectedInvocation`,
///     `fresh_root` and `normalized_snapshot` are the shared worker test shapes.
/// Why:
///     The workload ledger and invocations compare with the same normalization as worker fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // normalized ledger snapshot and invocations
/// ```
use crate::concurrent_worker_test_support::{
    ExpectedInvocation,
    fresh_root,
    normalized_snapshot,
};
use crate::seeded_random::{
    SeededRandom,
    derive_seed_from_number,
};
/// Import filesystem and path types for disposable roots and observations.
/// What:
///     `std::fs` creates directories,
/// writes the canary log and reads final files,
/// and `Path` borrows root paths.
/// Why:
///     The workload writes into a disposable root under the crate build directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, writeFile, readdir } from 'node:fs/promises';
/// ```
use std::fs;
use std::path::PathBuf;

/// What:
///  Check the shared capture metadata of the workload document.
/// Why:
///  The oracle must name its captured revision and normalization limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(fixture.sourceRevision).toBe(...)
/// ```
fn check_metadata(metadata: &FixtureMetadata) {
    assert_eq!(
        metadata.schema_version, 1,
        "workload fixture schema version"
    );
    assert_eq!(
        metadata.source_revision, "63a2f3e1edf08e978d3cb8f015de90bc5863381d",
        "captured workload source revision"
    );
    assert!(
        metadata
            .file_revisions
            .contains_key("package/git-policy/cli/e2e/scenario-baseline-editor-fixture.ts")
    );
    assert!(
        metadata
            .file_revisions
            .contains_key("package/git-policy/cli/e2e/scenario-baseline-hook-fixture.ts")
    );
    assert!(!metadata.normalization.normalized_fields.is_empty());
    assert!(!metadata.normalization.note.is_empty());
}

/// What:
///  Replay one captured workload case and compare every observed field.
/// Why:
///  Success cases,
///  failure controls and rejections share one exact assertion body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await definition.run(context); compare expectations, ledger, files, calls
/// ```
async fn replay_case(case: &WorkloadCase) {
    let scratch = fresh_root("workload-editors-and-hooks-");
    let root = scratch.path();
    create_directories(root);
    if let Some(content) = &case.input.hooks_log {
        fs::write(root.join("logs").join("hooks.jsonl"), content)
            .expect("the canary log is written");
    }
    let missing_git: bool = case.input.config.missing_git == Some(true);
    let (real_env, wrapper_env) = environments_for(root, missing_git);
    let repository: ScenarioRepository = repository_for(root, real_env, wrapper_env);
    let process: WorkloadFakeProcess = WorkloadFakeProcess::new(
        root.to_path_buf(),
        repository.branch.as_str(),
        case.input.config.clone(),
    );
    let mut ledger: WorkloadLedger = create_ledger();
    let label: String = format!("{}@{}", case.input.scenario, case.input.git_version);
    let scenario_seed: u32 = derive_seed_from_number(f64::from(case.input.seed), label.as_str());
    let scenario_random: SeededRandom = SeededRandom::new(scenario_seed);
    let mut workload_random: SeededRandom = scenario_random.fork("workload");
    let trace: CommitShapeTrace = CommitShapeTrace {
        schema_version: 1,
        source: String::new(),
        commit_count: 0,
        path_count: 0,
        commits: Vec::new(),
    };
    let context = ScenarioContext {
        repository: &repository,
        ledger: &mut ledger,
        random: &mut workload_random,
        trace: &trace,
        git_version: case.input.git_version.as_str(),
    };
    let result: Result<Expectations, String> =
        run(case.input.scenario.as_str(), context, &process).await;
    match (&case.rejection, &case.expectations) {
        (Some(rejection), None) => {
            let message = result.expect_err("the captured rejection is returned");
            assert_eq!(rejection.name, "FixtureCommandError");
            assert_eq!(
                message.replace(root.to_string_lossy().as_ref(), "<root>"),
                rejection.message,
                "{} rejection message",
                case.name
            );
        }
        (None, Some(expected)) => {
            let actual = result.unwrap_or_else(|error| {
                panic!("{}: workload failed unexpectedly: {error}", case.name)
            });
            assert_eq!(actual, *expected, "{} expectations", case.name);
        }
        _ => panic!(
            "{}: fixture must name either expectations or a rejection",
            case.name
        ),
    }
    let snapshot = ledger.snapshot();
    assert_eq!(
        workload_digest(snapshot.attempts.as_slice()),
        case.workload_digest,
        "{} workload digest",
        case.name
    );
    assert_eq!(
        normalized_snapshot(&snapshot),
        case.ledger,
        "{} ledger snapshot",
        case.name
    );
    let actual_invocations: Vec<ExpectedInvocation> = process.normalized_invocations();
    assert_eq!(
        actual_invocations, case.invocations,
        "{} invocations",
        case.name
    );
    let actual_files: Vec<(String, CapturedBytes)> = worktree_files(root)
        .into_iter()
        .map(|(path, bytes)| return (path, CapturedBytes(bytes)))
        .collect();
    let expected_files: Vec<(String, CapturedBytes)> = case
        .worktree_files
        .iter()
        .map(|file| return (file.path.clone(), file.bytes.clone()))
        .collect();
    assert_eq!(actual_files, expected_files, "{} worktree files", case.name);
    let actual_records: Vec<(String, String)> = work_records(root);
    let expected_records: Vec<(String, String)> = case
        .work_records
        .iter()
        .map(|record| return (record.placement.clone(), record.text.clone()))
        .collect();
    assert_eq!(
        actual_records, expected_records,
        "{} work records",
        case.name
    );
    let stale_path: PathBuf = root
        .join("repo")
        .join(".git")
        .join("refs")
        .join("heads")
        .join("stale.lock");
    match (&case.stale_lock, fs::read(stale_path)) {
        (Some(expected), Ok(bytes)) => {
            assert!(expected.present);
            assert_eq!(bytes, expected.bytes.0, "{} stale lock bytes", case.name);
        }
        (None, Err(error)) if error.kind() == std::io::ErrorKind::NotFound => {}
        (None, Ok(_)) => panic!("{}: unexpected stale lock", case.name),
        (None, Err(error)) => panic!("{}: unexpected stale lock read: {error}", case.name),
        (Some(_), Err(error)) => panic!("{}: missing stale lock: {error}", case.name),
    }
}

/// What:
///  Check every success workload on the three chosen seeds.
/// Why:
///  The success cases pin seeded bytes,
///  expectations,
///  invocations and final repository state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const c of successCases) await replayCase(c);
/// ```
/// What:
///  Check that the workload entry refuses an unsupported scenario name.
/// Why:
///  Dispatch must reject unknown names before touching repository or process state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(`unknown scenario ${name} ...`)
/// ```
#[tokio::test(flavor = "multi_thread")]
async fn unknown_scenario_run_is_rejected() {
    let fixture = workload_fixture();
    let sample = fixture.cases.first().expect("the fixture has a case");
    let scratch = fresh_root("workload-editors-and-hooks-unknown-");
    let root = scratch.path();
    create_directories(root);
    let (real_env, wrapper_env) = environments_for(root, false);
    let repository: ScenarioRepository = repository_for(root, real_env, wrapper_env);
    let process: WorkloadFakeProcess = WorkloadFakeProcess::new(
        root.to_path_buf(),
        repository.branch.as_str(),
        sample.input.config.clone(),
    );
    let mut ledger: WorkloadLedger = create_ledger();
    let mut random: SeededRandom = SeededRandom::new(0);
    let trace: CommitShapeTrace = CommitShapeTrace {
        schema_version: 1,
        source: String::new(),
        commit_count: 0,
        path_count: 0,
        commits: Vec::new(),
    };
    let context = ScenarioContext {
        repository: &repository,
        ledger: &mut ledger,
        random: &mut random,
        trace: &trace,
        git_version: sample.input.git_version.as_str(),
    };
    let error = run("baseline-unknown", context, &process)
        .await
        .expect_err("an unknown scenario name is refused");
    assert_eq!(error, super::unknown_scenario_message("baseline-unknown"));
    assert!(ledger.snapshot().attempts.is_empty());
    assert!(process.normalized_invocations().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn workload_success_cases_match_captured_cases() {
    let fixture = workload_fixture();
    check_metadata(&fixture.metadata);
    let mut replayed: usize = 0;
    for case in &fixture.cases {
        if case.name.contains("-success-seed-") {
            replay_case(case).await;
            replayed += 1;
        }
    }
    assert_eq!(replayed, 15, "five scenarios on three seeds");
    assert!(fixture.cases.iter().any(|case| {
        return case.input.scenario == CHECKER_POSITIVE_CONTROL_SCENARIO
            && case.name.contains("-success-seed-");
    }));
}

/// What:
///  Check every failure control of the captured workloads.
/// Why:
///  Failed commits,
///  missing warnings,
///  canary logs and settled victims must keep exact expectation details.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const c of failureControls) await replayCase(c);
/// ```
#[tokio::test(flavor = "multi_thread")]
async fn workload_failure_controls_match_captured_cases() {
    let fixture = workload_fixture();
    let mut controls: usize = 0;
    for case in &fixture.cases {
        if !case.name.contains("-success-seed-") && case.rejection.is_none() {
            replay_case(case).await;
            controls += 1;
        }
    }
    assert_eq!(controls, 5, "five expectation failure controls");
    assert!(fixture.cases.iter().any(|case| {
        return case
            .expectations
            .as_ref()
            .is_some_and(|entries| return cases_hold_false(entries.as_slice()));
    }));
}

/// What:
///  Tell whether any captured expectation is false.
/// Why:
///  The test asserts it exercised at least one failing expectation path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// entries.some((entry) => !entry.holds)
/// ```
fn cases_hold_false(
    entries: &[crate::commit_invariants_observation::ExpectationObservation]
) -> bool {
    return entries.iter().any(|entry| return !entry.holds);
}

/// What:
///  Check every captured workload rejection.
/// Why:
///  Refused starts and failed Git reads must keep the TypeScript error text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const c of rejectionCases) await replayCase(c);
/// ```
#[tokio::test(flavor = "multi_thread")]
async fn workload_rejections_match_captured_ts_errors() {
    let fixture = workload_fixture();
    let mut rejections: usize = 0;
    for case in &fixture.cases {
        if case.rejection.is_some() {
            replay_case(case).await;
            rejections += 1;
        }
    }
    assert_eq!(rejections, 2, "refused start and failed seed blob read");
}
