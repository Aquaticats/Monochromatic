//! What:
//!  Failure-propagation controls for the shared-file workload flow.
//! Why:
//!  Refused names,
//!  process starts,
//!  service restarts,
//!  settlement reads and tip reads must surface as errors before or after the right step.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scenario workload error-path controls
//! ```

/// Import the scenario context type.
/// What:
///     `ScenarioContext` carries the repository,
///     ledger,
///     seeded source and trace into `run`.
/// Why:
///     Failure tests call the same public entry as the happy-path flow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioContext } from './scenario-model-fixture.ts';
/// ```
use crate::concurrent_catalog_scenario_types::ScenarioContext;
/// Import ledger creation.
/// What:
///     `create_ledger` starts the empty ledger each failed run records into.
/// Why:
///     Tests assert which attempts finished before the failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createLedger } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger::create_ledger;
/// Import the disposable root helper.
/// What:
///     `fresh_root` creates a scratch directory under the crate target folder.
/// Why:
///     Each failure case gets its own cleaned folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtemp } from 'node:fs/promises';
/// ```
use crate::concurrent_worker_test_support::fresh_root;
/// Import the seeded source type.
/// What:
///     `SeededRandom` holds the captured workload fork seed for the scenario run.
/// Why:
///     The workload draws its decisions before the configured failure point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createSeededRandom } from './seeded-random-fixture.ts';
/// ```
use crate::seeded_random::SeededRandom;
/// Import the recording stand-ins and shared event log.
/// What:
///     `RecordingEventLog`,
///     `RecordingWorkloadProcess` and `RecordingEditsService` record actions and return configured refusals.
/// Why:
///     The tests prove failures stop the flow at the expected step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // recording worker process and server stand-ins
/// ```
use crate::workload_shared_edits_recording_standins::{
    RecordingEditsService,
    RecordingEventLog,
    RecordingWorkloadProcess,
};
/// Import the workload entry and scenario constant.
/// What:
///     `run` dispatches the workload and the constant selects the captured row.
/// Why:
///     Failure tests use one fixed scenario row for the repository base and outcomes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sharedNonOverlapping.run(context);
/// ```
use super::{
    workload_shared_edits_options::NON_OVERLAPPING_HUNKS_SCENARIO,
    run,
};
/// Import the reference corpus reader.
/// What:
///     `reference_document` yields the captured rows for the failure cases.
/// Why:
///     The tests avoid copying repository bytes and exit configurations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('workload_shared_edits_cases.json', 'utf8'))
/// ```
use crate::workload_shared_edits_reference_fixtures::reference_document;
/// Import test support helpers.
/// What:
///     `empty_trace`,
/// `find_row`,
/// `outcomes_for_row`,
/// `prepared_directory` and `repository_for_row`.
/// Why:
///     They build the disposable repository,
///     outcomes and expected trace used by every failure control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // shared flow test support
/// ```
use crate::workload_shared_edits_test_support::{
    empty_trace,
    find_row,
    outcomes_for_row,
    prepared_directory,
    repository_for_row,
};
/// Import filesystem and shared pointer types.
/// What:
///     `fs` writes the blocking settlement path and `Arc` shares the event log.
/// Why:
///     The settlement failure case makes one work-state path a non-directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, writeFile } from 'node:fs/promises';
/// ```
use std::fs;
use std::sync::Arc;

/// What:
///  Check that an unknown scenario name is rejected before any child or service action.
/// Why:
///  A missing dispatch branch must not return empty expectations or touch the repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(workloadOf('missing')).toBeUndefined();
/// ```
#[tokio::test(flavor = "multi_thread")]
async fn workload_rejects_unknown_scenario_name_before_any_action() {
    // What: Pick one captured row for a disposable repository.
    // Why: The context needs a real-shaped repository even though the name is refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const row = document.rows[0];
    // ```
    let document = reference_document();
    let row = find_row(&document, NON_OVERLAPPING_HUNKS_SCENARIO, 0);
    let scratch = fresh_root("workload-shared-edits-unknown-");
    let root = scratch.path();
    let repository = repository_for_row(root, row).expect("the scratch repository builds");
    // What: Build recording stand-ins that would show any action in the log.
    // Why: The unknown name must return before launching or restarting anything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const log = [];
    // ```
    let log = RecordingEventLog::new();
    let process = RecordingWorkloadProcess::new(
        repository.worktree.clone(),
        String::from("unused"),
        Vec::new(),
        Arc::clone(&log),
    );
    let service = RecordingEditsService::new(Arc::clone(&log), None);
    // What: Call the workload with a name outside the assigned scenarios.
    // Why: The rejection text must name the unknown scenario clearly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const error = await run('missing-workload', context, process, service);
    // ```
    let trace = empty_trace();
    let mut ledger = create_ledger();
    let mut random = SeededRandom::new(row.workload_seed);
    let error = {
        let context = ScenarioContext {
            repository: &repository,
            ledger: &mut ledger,
            random: &mut random,
            trace: &trace,
            git_version: row.git_version.as_str(),
        };
        run("missing-workload", context, &process, &service)
            .await
            .expect_err("an unknown scenario must be rejected")
    };
    assert_eq!(error, "unknown shared-file scenario: missing-workload");
    assert!(log.snapshot().is_empty(), "no process or service action ran");
    assert!(ledger.snapshot().attempts.is_empty());
    assert!(process.started_bytes().is_empty());
}

/// What:
///  Check that a refused first launch propagates out of the workload.
/// Why:
///  A real process start failure must surface as an error and leave no finished attempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const error = await startPreparedAttempt(...); // rejects
/// ```
#[tokio::test(flavor = "multi_thread")]
async fn workload_propagates_start_refusal() {
    // What: Build a scratch repository and a process that refuses its first start.
    // Why: The launch helper reads HEAD then starts the wrapper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const process = refusingStart('launch refused');
    // ```
    let document = reference_document();
    let row = find_row(&document, NON_OVERLAPPING_HUNKS_SCENARIO, 0);
    let scratch = fresh_root("workload-shared-edits-start-");
    let root = scratch.path();
    let repository = repository_for_row(root, row).expect("the scratch repository builds");
    let log = RecordingEventLog::new();
    let process = RecordingWorkloadProcess::new(
        repository.worktree.clone(),
        row.observed.tip.clone(),
        outcomes_for_row(row),
        Arc::clone(&log),
    )
    .refusing_start("launch refused");
    let service = RecordingEditsService::new(Arc::clone(&log), None);
    let trace = empty_trace();
    let mut ledger = create_ledger();
    let mut random = SeededRandom::new(row.workload_seed);
    let error = {
        let context = ScenarioContext {
            repository: &repository,
            ledger: &mut ledger,
            random: &mut random,
            trace: &trace,
            git_version: row.git_version.as_str(),
        };
        run(row.scenario.as_str(), context, &process, &service)
            .await
            .expect_err("a refused start must be an error")
    };
    assert_eq!(error, "launch refused");
    assert!(ledger.snapshot().attempts.is_empty());
    assert_eq!(log.snapshot(), vec!["head", "start-refused"]);
}

/// What:
///  Check that a refused service restart propagates before the second release and settlement.
/// Why:
///  The shared-file pair must not continue when the service restart needed for replay fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await service.restart(); // rejects
/// ```
#[tokio::test(flavor = "multi_thread")]
async fn workload_propagates_service_restart_refusal() {
    // What: Build a shared-file repository and a service that refuses restart.
    // Why: The first attempt still settles and is recorded before the restart call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const service = refusingRestart('restart refused');
    // ```
    let document = reference_document();
    let row = find_row(&document, NON_OVERLAPPING_HUNKS_SCENARIO, 0);
    let scratch = fresh_root("workload-shared-edits-restart-");
    let root = scratch.path();
    let repository = repository_for_row(root, row).expect("the scratch repository builds");
    let log = RecordingEventLog::new();
    let process = RecordingWorkloadProcess::new(
        repository.worktree.clone(),
        row.observed.tip.clone(),
        outcomes_for_row(row),
        Arc::clone(&log),
    );
    let second_label: &str = row.observed.exits[1].label.as_str();
    let service = RecordingEditsService::new(
        Arc::clone(&log),
        Some("restart refused"),
    )
    .probing_second_release(prepared_directory(root, second_label));
    let trace = empty_trace();
    let mut ledger = create_ledger();
    let mut random = SeededRandom::new(row.workload_seed);
    let error = {
        let context = ScenarioContext {
            repository: &repository,
            ledger: &mut ledger,
            random: &mut random,
            trace: &trace,
            git_version: row.git_version.as_str(),
        };
        run(row.scenario.as_str(), context, &process, &service)
            .await
            .expect_err("a refused restart must be an error")
    };
    assert_eq!(error, "restart refused");
    let snapshot = ledger.snapshot();
    assert_eq!(snapshot.attempts.len(), 1);
    assert_eq!(snapshot.attempts[0].label, "first");
    assert_eq!(process.release_seen(), vec![true]);
    assert_eq!(service.second_release_seen(), Some(false));
    assert_eq!(
        log.snapshot(),
        vec![
            "head",
            "start-0",
            "head",
            "start-1",
            "settle-0",
            "restart"
        ]
    );
}

/// What:
///  Check that a settlement directory read failure stops the shared-file pair before restart.
/// Why:
///  `settleServiceWork` must finish its after-commit wait before the service restarts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await settleServiceWork(gitDir); // rejects on ENOTDIR
/// ```
#[tokio::test(flavor = "multi_thread")]
async fn workload_propagates_service_settlement_failure() {
    // What: Build a shared-file repository and make the pending work path a regular file.
    // Why: Reading that directory then fails with ENOTDIR inside settle_service_work.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdir(join(gitDir, 'monochromatic-git-policy-cli', 'work'), { recursive: true });
    // writeFile(join(work, 'pending'), 'not a directory');
    // ```
    let document = reference_document();
    let row = find_row(&document, NON_OVERLAPPING_HUNKS_SCENARIO, 0);
    let scratch = fresh_root("workload-shared-edits-settle-");
    let root = scratch.path();
    let repository = repository_for_row(root, row).expect("the scratch repository builds");
    let work_directory = repository
        .git_dir
        .join("monochromatic-git-policy-cli")
        .join("work");
    fs::create_dir_all(work_directory.as_path()).expect("the work directory is created");
    fs::write(work_directory.join("pending"), "not a directory")
        .expect("the pending path is a file");
    let log = RecordingEventLog::new();
    let process = RecordingWorkloadProcess::new(
        repository.worktree.clone(),
        row.observed.tip.clone(),
        outcomes_for_row(row),
        Arc::clone(&log),
    );
    let service = RecordingEditsService::new(Arc::clone(&log), None);
    let trace = empty_trace();
    let mut ledger = create_ledger();
    let mut random = SeededRandom::new(row.workload_seed);
    let error = {
        let context = ScenarioContext {
            repository: &repository,
            ledger: &mut ledger,
            random: &mut random,
            trace: &trace,
            git_version: row.git_version.as_str(),
        };
        run(row.scenario.as_str(), context, &process, &service)
            .await
            .expect_err("a settlement read failure must be an error")
    };
    assert!(
        error.contains("Not a directory"),
        "the settlement error names ENOTDIR: {error}"
    );
    assert_eq!(ledger.snapshot().attempts.len(), 1);
    assert_eq!(
        log.snapshot(),
        vec!["head", "start-0", "head", "start-1", "settle-0"]
    );
}

/// What:
///  Check that a branch tip read failure propagates after both attempts finish.
/// Why:
///  The tip check needs real-Git output and must not pass an empty or missing tip silently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await realGit({ repository, args: ['cat-file', 'blob', 'HEAD:shared.txt'] }); // rejects
/// ```
#[tokio::test(flavor = "multi_thread")]
async fn workload_propagates_tip_read_refusal() {
    // What: Build a shared-file repository and a process that refuses the tip read.
    // Why: Both attempts land and settle before the final checked tip read fails.
    //
    // In TS you'd write (pseudocode):
    // ```
    // const process = refusingTip('tip refused');
    // ```
    let document = reference_document();
    let row = find_row(&document, NON_OVERLAPPING_HUNKS_SCENARIO, 0);
    let scratch = fresh_root("workload-shared-edits-tip-");
    let root = scratch.path();
    let repository = repository_for_row(root, row).expect("the scratch repository builds");
    let log = RecordingEventLog::new();
    let process = RecordingWorkloadProcess::new(
        repository.worktree.clone(),
        row.observed.tip.clone(),
        outcomes_for_row(row),
        Arc::clone(&log),
    )
    .refusing_tip("tip refused");
    let service = RecordingEditsService::new(Arc::clone(&log), None);
    let trace = empty_trace();
    let mut ledger = create_ledger();
    let mut random = SeededRandom::new(row.workload_seed);
    let error = {
        let context = ScenarioContext {
            repository: &repository,
            ledger: &mut ledger,
            random: &mut random,
            trace: &trace,
            git_version: row.git_version.as_str(),
        };
        run(row.scenario.as_str(), context, &process, &service)
            .await
            .expect_err("a tip read failure must be an error")
    };
    assert_eq!(error, "tip refused");
    assert_eq!(ledger.snapshot().attempts.len(), 2);
    assert_eq!(process.release_seen(), vec![true, true]);
    assert_eq!(
        log.snapshot(),
        vec![
            "head",
            "start-0",
            "head",
            "start-1",
            "settle-0",
            "restart",
            "settle-1",
            "tip-refused"
        ]
    );
}
