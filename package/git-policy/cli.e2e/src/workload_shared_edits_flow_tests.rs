//! What:
//!  Flow controls that run the real shared-file workloads against recording stand-ins.
//! Why:
//!  Tests prove the actual staging,
//!  marker,
//!  release,
//!  settlement,
//!  restart,
//!  tip read and error propagation sequence matches the captured TypeScript reference.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scenario-shared-file-fixture.ts and scenario-subsumption-fixture.ts workload controls
//! ```

/// Import the scenario context type.
/// What:
///     `ScenarioContext` carries the repository,
///     ledger,
///     seeded source and trace into `run`.
/// Why:
///     The flow tests call the public workload entry exactly as the suite runner does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioContext } from './scenario-model-fixture.ts';
/// ```
use crate::concurrent_catalog_scenario_types::ScenarioContext;
/// Import ledger creation and digest helpers.
/// What:
///     `create_ledger` starts an empty ledger and `workload_digest` computes the captured report digest.
/// Why:
///     Tests compare the finished attempts with the existing TypeScript report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createLedger, workloadDigest } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger::{
    create_ledger,
    workload_digest,
};
/// Import the shared-file path constant.
/// What:
///     `SHARED_PATH` is the path each attempt captured and the tip read named.
/// Why:
///     Ledger captures and fixture content compare on this path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHARED_PATH = 'shared.txt';
/// ```
use crate::scenario_file_hunks::SHARED_PATH;
/// Import the disposable root helper.
/// What:
///     `fresh_root` creates a scratch directory under the crate target folder.
/// Why:
///     Each flow case gets its own cleaned folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtemp } from 'node:fs/promises';
/// ```
use crate::concurrent_worker_test_support::fresh_root;
/// Import the seeded source and JavaScript number spelling.
/// What:
///     `SeededRandom` holds the captured workload fork and `javascript_number_to_string` formats exits.
/// Why:
///     The workload draws from one seed and the report spells exit codes the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createSeededRandom } from './seeded-random-fixture.ts';
/// ```
use crate::seeded_random::SeededRandom;
use crate::seeded_random_number_text::javascript_number_to_string;
/// Import the recording stand-ins and shared event log.
/// What:
///     `RecordingEventLog`,
///     `RecordingWorkloadProcess` and `RecordingEditsService` simulate children and the service.
/// Why:
///     The tests exercise the real workload logic without a live wrapper or host Git.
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
/// Import the workload entry and adjacent scenario constant.
/// What:
///     `run` dispatches the workload and the constant selects the adjacent captured row.
/// Why:
///     The flow tests call the public dispatch path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sharedNonOverlapping.run(context);
/// ```
use super::{
    workload_shared_edits_options::ADJACENT_EDITS_SCENARIO,
    run,
};
/// Import the reference corpus reader.
/// What:
///     `reference_document` yields the captured rows and `seed_report` reads current-service reports.
/// Why:
///     The tests compare every flow output with these durable oracles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('workload_shared_edits_cases.json', 'utf8'))
/// ```
use crate::workload_shared_edits_reference_fixtures::{
    reference_document,
    seed_report,
};
/// Import the shared flow test helpers.
/// What:
///     `empty_trace`,
/// `find_row`,
/// `outcomes_for_row`,
/// `prepared_directory` and `repository_for_row`.
/// Why:
///     They build the disposable repository,
///     outcomes and expected trace used by every flow control.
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
/// Import the shared pointer helper.
/// What:
///     `Arc` shares the event log between stand-ins and the test.
/// Why:
///     Multiple stand-ins and the test hold the same log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const log = { events: [] };
/// ```
use std::sync::Arc;

/// What:
///  Run the real workload for every captured seed-and-scenario row.
/// Why:
///  The returned expectations,
///  ledger attempts,
///  staged bytes,
///  releases and service restart order must match TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const expectations = await definition.run(context);
/// expect(expectations).toEqual(row.expectations);
/// ```
#[tokio::test(flavor = "multi_thread")]
async fn workload_flow_matches_every_captured_row() {
    // What: Parse the corpus once and run each row in its own disposable root.
    // Why: Each row has its own seed and repository seed bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const document = JSON.parse(readFileSync(...));
    // ```
    let document = reference_document();
    for row in &document.rows {
        // What: Create the disposable root and repository with captured seed bytes.
        // Why: The real workload reads and writes the shared base file there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = await mkdtemp(...);
        // const repository = await createScenarioRepository({ root, options, service });
        // ```
        let scratch = fresh_root("workload-shared-edits-flow-");
        let root = scratch.path();
        let repository = repository_for_row(root, row)
            .unwrap_or_else(|error| panic!("{} seed {} repository: {error}", row.scenario, row.seed));
        let log = RecordingEventLog::new();
        let outcomes = outcomes_for_row(row);
        let process = RecordingWorkloadProcess::new(
            repository.worktree.clone(),
            row.observed.tip.clone(),
            outcomes,
            Arc::clone(&log),
        );
        let second_label: &str = row
            .observed
            .exits
            .get(1)
            .map(|exit| return exit.label.as_str())
            .expect("a row records two exits");
        let service = RecordingEditsService::new(Arc::clone(&log), None)
            .probing_second_release(prepared_directory(root, second_label));
        // What: Build the context with the captured workload fork seed.
        // Why: The suite passes `random.fork('workload')` unchanged to the scenario.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const context = { repository, ledger, random: createSeededRandom(row.workloadSeed), trace, gitVersion: row.gitVersion };
        // ```
        let trace = empty_trace();
        let mut ledger = create_ledger();
        let mut workload_random = SeededRandom::new(row.workload_seed);
        let result = {
            let context = ScenarioContext {
                repository: &repository,
                ledger: &mut ledger,
                random: &mut workload_random,
                trace: &trace,
                git_version: row.git_version.as_str(),
            };
            run(row.scenario.as_str(), context, &process, &service).await
        };
        // What: Compare the expectation records with the captured oracle.
        // Why: Names,
        //       order,
        //       holds flags and failure details must match exactly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(expectations).toEqual(row.expectations);
        // ```
        let expectations = result
            .unwrap_or_else(|error| panic!("{} seed {} run: {error}", row.scenario, row.seed));
        assert_eq!(
            expectations, row.expectations,
            "{} seed {} expectations",
            row.scenario, row.seed
        );
        // What: Check the captured observed arrivals name both agents with marker outcomes.
        // Why: The preparation expectation accepts only marker arrivals in agent order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(row.observed.arrivals.map((entry) => entry.arrival)).toEqual(['marker', 'marker']);
        // ```
        assert_eq!(
            row.observed.arrivals.len(),
            row.observed.exits.len(),
            "{} seed {} observed arrival count",
            row.scenario,
            row.seed
        );
        for (index, arrival) in row.observed.arrivals.iter().enumerate() {
            assert_eq!(arrival.arrival, "marker");
            assert_eq!(
                arrival.label, row.observed.captured[index].label,
                "{} seed {} arrival {index} label",
                row.scenario, row.seed
            );
        }
        // What: Inspect the finished ledger attempts.
        // Why: Labels,
        //       exits and captured text prove each launch observed its intended bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const snapshot = ledger.snapshot();
        // ```
        let snapshot = ledger.snapshot();
        assert_eq!(
            snapshot.attempts.len(),
            row.observed.exits.len(),
            "{} seed {} attempt count",
            row.scenario,
            row.seed
        );
        // What: Compare the finished workload digest and exits with the existing TypeScript report.
        // Why: This connects the real Rust workload output with the captured live-service oracle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(workloadDigest(attempts)).toBe(reportRow.workload);
        // ```
        let report = seed_report(row.seed);
        let report_row = report
            .rows
            .iter()
            .find(|entry| {
                return entry.scenario == row.scenario && entry.git == row.git_version;
            })
            .unwrap_or_else(|| panic!("{} seed {} report row", row.scenario, row.seed));
        let digest: String = workload_digest(snapshot.attempts.as_slice());
        let report_digest: &str = report_row
            .workload
            .as_deref()
            .expect("a passing captured row records a workload digest prefix");
        assert!(
            digest.starts_with(report_digest),
            "{} seed {} workload digest {digest} does not start with report prefix {report_digest}",
            row.scenario,
            row.seed
        );
        let mut actual_exits: Vec<String> = Vec::with_capacity(snapshot.attempts.len());
        for attempt in &snapshot.attempts {
            actual_exits.push(format!(
                "{}={}",
                attempt.label,
                javascript_number_to_string(attempt.outcome.exit_code)
            ));
        }
        assert_eq!(
            actual_exits, report_row.exits,
            "{} seed {} report exits",
            row.scenario, row.seed
        );
        for (index, attempt) in snapshot.attempts.iter().enumerate() {
            // What: Compare the attempt label and exit with the captured observation.
            // Why: Both agents must finish in order with the expected result.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // expect(attempt.label).toBe(row.observed.captured[index].label);
            // expect(attempt.outcome.exitCode).toBe(row.observed.exits[index].exitCode);
            // ```
            assert_eq!(
                attempt.label,
                row.observed.captured[index].label,
                "{} seed {} attempt {index} label",
                row.scenario,
                row.seed
            );
            assert_eq!(
                attempt.outcome.exit_code,
                row.observed.exits[index].exit_code as f64,
                "{} seed {} attempt {index} exit",
                row.scenario,
                row.seed
            );
            // What: Compare the recorded captured bytes with the observed text.
            // Why: This proves the launch captured the prepared content for the shared path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // expect(attempt.captured[0].bytes.toString('utf8')).toBe(row.observed.captured[index].text);
            // ```
            let captured = attempt
                .captured
                .first()
                .expect("an attempt captured one path");
            assert_eq!(captured.path, SHARED_PATH);
            let bytes = captured
                .bytes
                .as_ref()
                .expect("the captured shared path has bytes");
            let text = String::from_utf8(bytes.0.clone()).expect("captured text is UTF-8");
            assert_eq!(
                text, row.observed.captured[index].text,
                "{} seed {} attempt {index} captured text",
                row.scenario, row.seed
            );
        }
        // What: Check the two start-time worktree byte snapshots.
        // Why: The first start must see the first prepared edit and the second its own preparation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(process.startedBytes).toEqual([content.first, content.second]);
        // ```
        let expected_starts = vec![
            row.content.first.as_bytes().to_vec(),
            row.content.second.as_bytes().to_vec(),
        ];
        assert_eq!(
            process.started_bytes(),
            expected_starts,
            "{} seed {} start bytes",
            row.scenario, row.seed
        );
        // What: Check that both settlements saw their release files.
        // Why: The flow must publish a release before awaiting each finished record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(process.releaseSeen).toEqual([true, true]);
        // ```
        assert_eq!(
            process.release_seen(),
            vec![true, true],
            "{} seed {} release order",
            row.scenario,
            row.seed
        );
        // What: Compare the full event order with the scenario's service actions.
        // Why: Shared-file scenarios restart between the first settlement and the second finish,
        //      while the adjacent scenario never restarts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(events).toEqual(expectedEvents);
        // ```
        let events = log.snapshot();
        let expected_events: Vec<&str> = if row.service_actions.is_empty() {
            assert_eq!(service.second_release_seen(), None);
            vec![
                "head",
                "start-0",
                "head",
                "start-1",
                "settle-0",
                "settle-1",
                "tip",
            ]
        } else {
            assert_eq!(
                row.service_actions,
                vec![
                    String::from("settle-service-work"),
                    String::from("restart-service"),
                ]
            );
            assert_eq!(
                service.second_release_seen(),
                Some(false),
                "{} seed {} second release is absent at restart",
                row.scenario,
                row.seed
            );
            vec![
                "head",
                "start-0",
                "head",
                "start-1",
                "settle-0",
                "restart",
                "settle-1",
                "tip",
            ]
        };
        assert_eq!(
            events, expected_events,
            "{} seed {} event order",
            row.scenario, row.seed
        );
    }
}

/// What:
///  Check the adjacent scenario's no-restart event order through its own captured row.
/// Why:
///  The adjacent flow prepares two agents and never restarts its service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sharedAdjacent.run(context);
/// ```
#[tokio::test(flavor = "multi_thread")]
async fn workload_adjacent_flow_has_no_service_restart() {
    // What: Pick the adjacent captured row and run it with recording stand-ins.
    // Why: This explicitly covers the branch that does not call restart.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const row = document.rows.find((row) => row.scenario === 'shared-file-adjacent-edits');
    // ```
    let document = reference_document();
    let row = find_row(&document, ADJACENT_EDITS_SCENARIO, 1);
    let scratch = fresh_root("workload-shared-edits-adjacent-");
    let root = scratch.path();
    let repository = repository_for_row(root, row).expect("the scratch repository builds");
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
    let expectations = {
        let context = ScenarioContext {
            repository: &repository,
            ledger: &mut ledger,
            random: &mut random,
            trace: &trace,
            git_version: row.git_version.as_str(),
        };
        run(row.scenario.as_str(), context, &process, &service)
            .await
            .expect("the adjacent flow succeeds")
    };
    assert_eq!(expectations, row.expectations);
    assert_eq!(service.second_release_seen(), None);
    assert_eq!(
        log.snapshot(),
        vec![
            "head",
            "start-0",
            "head",
            "start-1",
            "settle-0",
            "settle-1",
            "tip"
        ]
    );
}
