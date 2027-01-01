//! What:
//!  Behavior controls beside the captured workload fixture cases.
//! Why:
//!  Unknown names,
//!  Git version routing,
//!  live report rows and planted guard failures are checked without repeating fixture replay.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // controls over the assigned scenario names and their guards
//! ```

/// Import the shared fixture and case helpers.
/// What:
///     `fixture`,
/// `fixture_root_for_controls` and `repository_for_controls` build captured cases and controls.
/// Why:
///     These tests read the fixture rows and build disposable repositories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixture, runCase } from './test-support';
/// ```
use super::test_support::{
    fixture,
    fixture_root_for_controls,
    repository_for_controls,
};
/// Import the trace record and a lock for the invocation log.
/// What:
///     `CommitShapeTrace` fills the scenario context and `Mutex` owns recorded invocations.
/// Why:
///     The control builds a complete context and a fresh process stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trace: CommitShapeTrace = { schemaVersion: 1, source: '', commitCount: 0, pathCount: 0, commits: [] };
/// ```
use crate::commit_shape_trace::CommitShapeTrace;
/// Import the saved report reader.
/// What:
///     `parse_saved_report` reads the committed current-service TypeScript reports.
/// Why:
///     Live comparisons check workload prefixes,
///     verdicts,
///     exits and skip reasons against those reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('fixtures/concurrent-commit-suite/current-service/seed-0.json', 'utf8'))
/// ```
use crate::concurrent_catalog_report_verification::parse_saved_report;
/// Import the scenario catalog and fit decision.
/// What:
///     `scenario_catalog` supplies the real catalog entries and
///     `scenario_git_fit` routes Git versions without duplicating skip logic.
/// Why:
///     The routing control pins both the run and skip paths through existing modules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fit = scenarioGitFit({ definition, gitVersion });
/// ```
use crate::concurrent_catalog_scenario_catalog::scenario_catalog;
/// Import the scenario outcome builder and ledger records.
/// What:
///     `all_succeeded`,
/// `create_ledger` and the attempt records build planted guard controls.
/// Why:
///     The planted controls prove the expectations can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(expectation.holds).toBe(false);
/// ```
use crate::concurrent_catalog_scenario_outcome::all_succeeded;
use crate::concurrent_catalog_scenario_types::{
    ScenarioContext,
    ScenarioDefinition,
    ScenarioGitFit,
    scenario_git_fit,
};
use crate::concurrent_report_ledger::create_ledger;
use crate::concurrent_report_ledger_model::{
    AttemptMode,
    AttemptRecord,
    AuxiliaryRecord,
    ProcessOutcome,
};
/// Import the seeded source.
/// What:
///     `SeededRandom` rebuilds a scenario source.
/// Why:
///     The unknown-name control starts from the same seeded source shape as a scenario.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const random = createSeededRandom(0);
/// ```
use crate::seeded_random::SeededRandom;
/// Import the recording process stand-in and its mode enum.
/// What:
///     `WorkloadRecordingProcess` records invocations and `StandinMode` selects its answers.
/// Why:
///     The unknown-name control runs through the same typed process boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const process = new WorkloadRecordingProcess(mode);
/// ```
use crate::workload_index_and_degradation_recording_process::{
    StandinMode,
    WorkloadRecordingProcess,
};
use std::sync::Mutex;

/// What:
///  Scenario names this module serves.
/// Why:
///  Tests look up the repository and workload rows by the assigned names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = ['interleaved-index-writers', 'replay-unavailable-fails-fast', 'replay-unavailable-disjoint-burst'];
/// ```
const ASSIGNED_SCENARIOS: [&str; 3] = [
    "interleaved-index-writers",
    "replay-unavailable-fails-fast",
    "replay-unavailable-disjoint-burst",
];

/// What:
///  The Git version the captured TypeScript references ran against.
/// Why:
///  Scenario seed derivation and live report rows name this release.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gitVersion = '2.56.1';
/// ```
const CAPTURED_GIT_VERSION: &str = "2.56.1";

/// What:
///  Reject names outside the assigned scenario set.
/// Why:
///  Unknown names must fail before a repository or process is touched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await expect(run('unknown', context, process)).rejects.toThrow('unknown workload scenario name');
/// ```
#[tokio::test(flavor = "multi_thread")]
async fn unknown_scenario_names_are_rejected() {
    let mut random: SeededRandom = SeededRandom::new(0);
    let options_error =
        crate::workload_index_and_degradation::repository_options("not-a-scenario", &mut random)
            .expect_err("an unknown name is refused");
    assert_eq!(
        options_error,
        "unknown workload scenario name: not-a-scenario"
    );
    let root = fixture_root_for_controls("workload-index-and-degradation-unknown-");
    let repository = repository_for_controls(root.path());
    let mut ledger = create_ledger();
    let process = WorkloadRecordingProcess {
        mode: StandinMode::IndexWritersNormal,
        invocations: Mutex::new(Vec::new()),
    };
    let trace: CommitShapeTrace = CommitShapeTrace {
        schema_version: 1,
        source: String::new(),
        commit_count: 0,
        path_count: 0,
        commits: Vec::new(),
    };
    let context: ScenarioContext<'_, crate::concurrent_repository_model::ScenarioRepository> =
        ScenarioContext {
            repository: &repository,
            ledger: &mut ledger,
            random: &mut random,
            trace: &trace,
            git_version: CAPTURED_GIT_VERSION,
        };
    let error = crate::workload_index_and_degradation::run("not-a-scenario", context, &process)
        .await
        .expect_err("an unknown name is refused");
    assert_eq!(error, "unknown workload scenario name: not-a-scenario");
    assert_eq!(ledger.snapshot().attempts.len(), 0);
    assert_eq!(ledger.snapshot().worktree.len(), 0);
    assert!(process.normalized_invocations(root.path()).is_empty());
}

/// What:
///  Route the assigned scenarios through the existing Git version checks.
/// Why:
///  Replay degradation runs only before replay plumbing and skips on newer Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(scenarioGitFit(definition, '2.56.1')).toEqual(skip);
/// expect(scenarioGitFit(definition, '2.39.5')).toEqual(runs);
/// ```
#[test]
fn replay_git_version_routing_skips_and_runs() {
    let catalog: Vec<ScenarioDefinition> = scenario_catalog();
    for name in ASSIGNED_SCENARIOS {
        let definition = catalog
            .iter()
            .find(|entry| return entry.name == name)
            .expect("the assigned scenario is in the catalog");
        if name == "interleaved-index-writers" {
            assert_eq!(
                scenario_git_fit(definition, "2.56.1"),
                ScenarioGitFit::Runs,
                "{name} runs on current Git"
            );
            continue;
        }
        assert_eq!(
            scenario_git_fit(definition, "2.56.1"),
            ScenarioGitFit::Skipped(String::from("proves degradation only before Git 2.40.0")),
            "{name} skips on current Git"
        );
        assert_eq!(
            scenario_git_fit(definition, "2.39.5"),
            ScenarioGitFit::Runs,
            "{name} runs before replay plumbing"
        );
    }
}

/// What:
///  Compare live current-service report facts with the captured workload oracle.
/// Why:
///  The accepted index writer runs keep the TypeScript live workload digests and exits;
///  the replay scenarios skip on Git 2.56.1 with the recorded reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(row.workload).toBe(digest.slice(0, 12));
/// ```
#[test]
fn live_report_rows_match_captured_workloads() {
    let document = fixture();
    let reports: [(&str, u32); 3] = [
        (
            include_str!("../fixtures/concurrent-commit-suite/current-service/seed-0.json"),
            0,
        ),
        (
            include_str!("../fixtures/concurrent-commit-suite/current-service/seed-1.json"),
            1,
        ),
        (
            include_str!(
                "../fixtures/concurrent-commit-suite/current-service/seed-4294967295.json"
            ),
            4294967295,
        ),
    ];
    for (text, seed) in reports {
        let report = parse_saved_report(text).expect("the saved report parses");
        for row in &report.rows {
            if !ASSIGNED_SCENARIOS.contains(&row.scenario.as_str()) {
                continue;
            }
            let work_case = document
                .workloads
                .iter()
                .find(|case| {
                    let normal_mode: bool = case.mode == "normal" || case.mode == "burst-even";
                    return case.scenario == row.scenario && case.seed == seed && normal_mode;
                })
                .expect("the report scenario has a normal captured case");
            if row.scenario == "interleaved-index-writers" {
                let digest = work_case
                    .workload_digest
                    .as_ref()
                    .expect("the accepted case has a digest");
                let reported = row
                    .workload
                    .as_ref()
                    .expect("the accepted report row has a workload prefix");
                assert_eq!(
                    digest.get(..reported.len()),
                    Some(reported.as_str()),
                    "seed {seed} workload prefix"
                );
                assert_eq!(row.result, "PASS", "seed {seed} result");
                assert!(row.violations.is_empty(), "seed {seed} violations");
                let mut expected_exits: Vec<String> = work_case
                    .ledger
                    .attempts
                    .iter()
                    .map(|attempt| return format!("{}=0", attempt.label))
                    .collect();
                expected_exits.sort();
                let mut reported_exits: Vec<String> = row.exits.clone();
                reported_exits.sort();
                assert_eq!(reported_exits, expected_exits, "seed {seed} exits");
            } else {
                assert_eq!(row.result, "SKIP", "seed {seed} {}", row.scenario);
                assert_eq!(
                    row.reason.as_deref(),
                    Some("proves degradation only before Git 2.40.0"),
                    "seed {seed} {} skip reason",
                    row.scenario
                );
                assert!(row.workload.is_none(), "seed {seed} skipped workload");
            }
            assert_eq!(row.git, CAPTURED_GIT_VERSION, "seed {seed} Git release");
        }
    }
}

/// What:
///  A stale staged-entry check proves the lost-entry expectation fails.
/// Why:
///  The guard must fail on a planted auxiliary that claims a lost staged entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(stagedEntriesKept({ staged, auxiliaries, indexHolds: () => false }).holds).toBe(false);
/// ```
#[test]
fn planted_lost_staged_entry_fails_the_expectation() {
    let staged: Vec<String> = vec![String::from("staged-0.txt")];
    let auxiliaries: Vec<AuxiliaryRecord> = vec![AuxiliaryRecord {
        label: String::from("add staged-0.txt"),
        outcome: ProcessOutcome {
            exit_code: 0.0,
            signal: None,
            stdout: String::new(),
            stderr: String::new(),
            duration_ms: 0.0,
        },
        must_succeed: true,
        wrapper: true,
    }];
    let lost = super::index_writers::lost_staged_entries(
        staged.as_slice(),
        auxiliaries.as_slice(),
        |_path| return false,
    );
    let expectation = super::index_writers::staged_entries_kept(lost.as_slice());
    assert!(!expectation.holds, "a lost entry must fail the expectation");
    assert_eq!(expectation.detail, "staged entries lost: staged-0.txt");
    let all_kept = super::index_writers::lost_staged_entries(
        staged.as_slice(),
        auxiliaries.as_slice(),
        |_path| return true,
    );
    let kept = super::index_writers::staged_entries_kept(all_kept.as_slice());
    assert!(kept.holds, "a kept entry must pass the expectation");
    assert_eq!(kept.detail, "staged entries lost: ");
}

/// What:
///  The shared all-succeeded expectation still reports failed attempts.
/// Why:
///  The index writer workload reuses the existing expectation builder unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(allSucceeded({ name: 'all-commits-succeed', attempts }).holds).toBe(false);
/// ```
#[test]
fn failed_commit_still_fails_the_shared_expectation() {
    let attempt = AttemptRecord {
        label: String::from("w0"),
        token: String::from("E2E-TOKEN-w0"),
        mode: AttemptMode::Explicit,
        selected_paths: vec![String::from("w-0.txt")],
        captured: Vec::new(),
        started_at: 0.0,
        head_before: String::new(),
        expected_branch: String::from("main"),
        outcome: ProcessOutcome {
            exit_code: 1.0,
            signal: None,
            stdout: String::from("nothing to commit\n"),
            stderr: String::from("boom\n"),
            duration_ms: 0.0,
        },
        killed: false,
        requires_remote: true,
    };
    let expectation = all_succeeded("all-commits-succeed", &[attempt]);
    assert!(!expectation.holds);
    assert_eq!(
        expectation.detail,
        "w0 exited 1: boom; stdout: nothing to commit"
    );
}
