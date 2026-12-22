//! What:
//!  Captured-fixture controls for repository options,
//!  trace plans and the public workload entry.
//! Why:
//!  The standard commit port must match the TypeScript repository seeds and planning rows
//!  and refuse names outside the assigned group.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // repository options, trace plan and unknown-name controls
//! ```

use super::test_support::fixture_support::{
    create_fixture_layout,
    parse_fixture,
    parse_repository_options,
    tracked_trace,
};
use super::test_support::process_support::NativeWorkerProcess;
use super::trace_scenarios::replay_trace_of;
use super::{
    MAX_JITTER_MS,
    repository_options,
    run,
};
use crate::concurrent_catalog_scenario_types::ScenarioContext;
use crate::concurrent_report_ledger::create_ledger;
use crate::concurrent_worker_test_support::fresh_root;
use crate::seeded_random::{
    SeededRandom,
    derive_seed_from_number,
};
use crate::trace_replay_fixture_records::{
    parse_plan,
    parse_window,
};
use crate::trace_replay_planning::plan_trace_operations;
use crate::trace_replay_window::select_trace_window;
use serde_json::Value;

/// What:
///  Check one scenario repository option result against captured rows.
/// Why:
///  The fixture records every option field and exact seed file bytes for each owner seed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(definition.repository(random.fork('repository'))).toEqual(row.options);
/// ```
#[test]
fn repository_options_match_captured_rows() {
    // What: Parse the committed repository option fixture.
    // Why: Each row pins one scenario and owner seed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = JSON.parse(await readFile('repository_options.json', 'utf8'));
    // ```
    let fixture: Value = parse_fixture(include_str!(
        "../fixtures/workload-standard-commits/repository_options.json"
    ));
    // What: Visit each captured scenario and seed row.
    // Why: All assigned scenarios across the three owner seeds are checked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const row of fixture.rows) { ... }
    // ```
    let rows = fixture["rows"].as_array().expect("repository option rows are a list");
    for row in rows {
        // What: Read the scenario name and owner seed from this row.
        // Why: The test derives the exact suite generator fork from those inputs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { name, seed, label } = row;
        // ```
        let name: &str = row["name"].as_str().expect("row name is text");
        let seed: f64 = row["seed"].as_f64().expect("row seed is a number");
        let label: &str = row["label"].as_str().expect("row label is text");
        // What: Derive the scenario root seed from the owner seed and label.
        // Why: The lifecycle uses this exact seed before forking repository and workload sources.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rootSeed = deriveSeed({ seed, label });
        // ```
        let root_seed: u32 = derive_seed_from_number(seed, label);
        assert_eq!(
            u64::from(root_seed),
            row["rootSeed"].as_u64().expect("row root seed is unsigned"),
            "{name} seed {seed} root seed"
        );
        // What: Build the scenario root random source and its two child forks.
        // Why: Repository options receive the repository fork and the workload fork is pinned too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rootRandom = createSeededRandom(rootSeed);
        // const repositoryRandom = rootRandom.fork('repository');
        // ```
        let root_random: SeededRandom = SeededRandom::new(root_seed);
        let repository_random: SeededRandom = root_random.fork("repository");
        assert_eq!(
            repository_random.seed(),
            row["repositoryForkSeed"]
                .as_f64()
                .expect("row repository fork seed is numeric"),
            "{name} seed {seed} repository fork"
        );
        assert_eq!(
            root_random.fork("workload").seed(),
            row["workloadForkSeed"]
                .as_f64()
                .expect("row workload fork seed is numeric"),
            "{name} seed {seed} workload fork"
        );
        // What: Clone the repository source to check that option building does not advance it.
        // Why: TypeScript seedTexts forks children from the starting seed and leaves parent state untouched.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const before = repositoryRandom;
        // ```
        let mut mutable_random: SeededRandom = repository_random.clone();
        let mut before_check: SeededRandom = repository_random.clone();
        // What: Build the repository options through the public entry.
        // Why: This is the function the future runtime calls for the scenario definition.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const actual = repository_options(name, mutableRandom);
        // ```
        let actual = repository_options(name, &mut mutable_random)
            .expect("the captured scenario name is known");
        // What: Compare the full option record and its seed file bytes.
        // Why: Any changed path,
        //  option default or byte spelling fails this oracle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(actual).toEqual(parseRepositoryOptions(row.options));
        // ```
        let expected = parse_repository_options(&row["options"]);
        assert_eq!(actual, expected, "{name} seed {seed} options");
        // What: Confirm the parent generator state did not advance.
        // Why: Forking seeded files must not shift later scenario decisions.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(mutableRandom.next()).toBe(before.next());
        // ```
        let mut after_check: SeededRandom = mutable_random;
        assert_eq!(
            before_check.next_float().to_bits(),
            after_check.next_float().to_bits(),
            "{name} seed {seed} parent state"
        );
    }
}

/// What:
///  Check the exported jitter bound against the captured summary.
/// Why:
///  Other scenario modules reuse the export and it must keep the TypeScript value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(MAX_JITTER_MS).toBe(40);
/// ```
#[test]
fn max_jitter_matches_captured_summary() {
    // What: Parse the capture summary document.
    // Why: It records the exported constant captured from TypeScript.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const summary = JSON.parse(await readFile('capture_summary.json', 'utf8'));
    // ```
    let summary: Value = parse_fixture(include_str!(
        "../fixtures/workload-standard-commits/capture_summary.json"
    ));
    // What: Compare the exported constant with the captured number.
    // Why: The value is part of the reusable scenario API.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(MAX_JITTER_MS).toBe(summary.maxJitterMs);
    // ```
    assert_eq!(
        MAX_JITTER_MS,
        summary["maxJitterMs"]
            .as_f64()
            .expect("summary maxJitterMs is numeric")
    );
}

/// What:
///  Check seeded trace windows and planned operations against captured rows.
/// Why:
///  Both trace workloads consume this window and plan,
///  so seeded decisions and path lists must match before workload replay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(planTraceOperations(selectTraceWindow({ trace, random: workload.fork('window'), length, maxChanges }))).toEqual(row);
/// ```
#[test]
fn trace_plans_match_captured_rows() {
    // What: Parse the captured trace plan fixture and load the tracked trace.
    // Why: Planning reads the same trace document the scenarios receive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = JSON.parse(await readFile('trace_plans.json', 'utf8'));
    // ```
    let fixture: Value = parse_fixture(include_str!(
        "../fixtures/workload-standard-commits/trace_plans.json"
    ));
    let trace = tracked_trace();
    let replay_trace = replay_trace_of(&trace);
    // What: Visit each scenario and seed row.
    // Why: Every owner seed checks both sequential and concurrent trace windows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const row of fixture.rows) { ... }
    // ```
    let rows = fixture["rows"].as_array().expect("trace plan rows are a list");
    for row in rows {
        // What: Read this row's scenario name,
        //  owner seed and label.
        // Why: Those inputs derive the workload and window generator forks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { name, seed, label } = row;
        // ```
        let name: &str = row["name"].as_str().expect("row name is text");
        let seed: f64 = row["seed"].as_f64().expect("row seed is a number");
        let label: &str = row["label"].as_str().expect("row label is text");
        // What: Derive the scenario root seed and window fork.
        // Why: Window selection draws from workload random forked with `window`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const windowRandom = createSeededRandom(deriveSeed({ seed, label })).fork('workload').fork('window');
        // ```
        let root_seed: u32 = derive_seed_from_number(seed, label);
        let workload_random: SeededRandom = SeededRandom::new(root_seed).fork("workload");
        let mut window_random: SeededRandom = workload_random.fork("window");
        assert_eq!(
            window_random.seed(),
            row["windowForkSeed"]
                .as_f64()
                .expect("row window fork seed is numeric"),
            "{name} seed {seed} window fork"
        );
        // What: Read the window length and per-commit change cap.
        // Why: Both bounds affect eligible commits and the seeded start draw.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { length, maxChanges } = row;
        // ```
        let length: f64 = row["length"].as_f64().expect("row length is numeric");
        let max_changes: f64 = row["maxChanges"].as_f64().expect("row maxChanges is numeric");
        // What: Select the trace window with the merged implementation.
        // Why: Its seeded draw and eligibility filter must match the captured commits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const window = selectTraceWindow({ trace: replayTrace, random: windowRandom, length, maxChanges });
        // ```
        let window = select_trace_window(
            &replay_trace,
            &mut window_random,
            length,
            max_changes,
        )
        .expect("the captured trace window selection is accepted");
        // What: Compare the selected commits with the captured window rows.
        // Why: Commit order and change shapes must match the TypeScript planner input.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(window).toEqual(parseWindow(row.window));
        // ```
        let expected_window = parse_window(
            row["window"]
                .as_array()
                .expect("row window is a list"),
        );
        assert_eq!(window, expected_window, "{name} seed {seed} window");
        // What: Plan operations and seeds from the selected window.
        // Why: Path names,
        //  adds,
        //  selected paths and seed records must match the captured plan.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(planTraceOperations(window)).toEqual(row.operations/seeds);
        // ```
        let plan = plan_trace_operations(window.as_slice());
        let expected_plan = parse_plan(row);
        assert_eq!(plan, expected_plan, "{name} seed {seed} plan");
    }
}

/// What:
///  Check that unknown scenario names are refused by both public entries.
/// Why:
///  The catalog route must not silently accept a name outside the assigned group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => repositoryOptions('unknown-scenario', random)).toThrow();
/// await expectRejects(run('unknown-scenario', context, process));
/// ```
#[tokio::test]
async fn unknown_scenario_names_are_refused() {
    // What: Build a fresh random source and request options for an unknown name.
    // Why: Unknown names must fail before producing any seed files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // repositoryOptions('unknown-scenario', random);
    // ```
    let mut random: SeededRandom = SeededRandom::new(0);
    let options_error = repository_options("unknown-scenario", &mut random)
        .expect_err("an unknown option scenario is refused");
    assert!(options_error.contains("unknown-scenario"));
    // What: Parse one captured option record to build a valid minimal repository.
    // Why: The public run entry still needs repository and context types to receive the unknown name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const options = JSON.parse(await readFile('repository_options.json', 'utf8')).rows[0].options;
    // ```
    let fixture: Value = parse_fixture(include_str!(
        "../fixtures/workload-standard-commits/repository_options.json"
    ));
    let options = parse_repository_options(&fixture["rows"][0]["options"]);
    // What: Create a disposable root and fixture layout.
    // Why: The context needs a valid concrete repository record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = await mkdtempDisposable(...);
    // ```
    let root = fresh_root("workload-standard-commits-unknown-");
    let layout = create_fixture_layout(
        root.path(),
        &options,
        &std::collections::BTreeMap::new(),
    )
    .expect("the fixture layout is created");
    // What: Build the context with an empty ledger,
    //  seeded source and tracked trace.
    // Why: Unknown dispatch must fail without touching repository or process work.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const context = { repository, ledger: createLedger(), random, trace, gitVersion: '2.56.1' };
    // ```
    let trace = tracked_trace();
    let mut ledger = create_ledger();
    let mut workload_random: SeededRandom = SeededRandom::new(0);
    let context = ScenarioContext {
        repository: &layout.repository,
        ledger: &mut ledger,
        random: &mut workload_random,
        trace: &trace,
        git_version: "2.56.1",
    };
    let process = NativeWorkerProcess::trace();
    // What: Request the unknown workload scenario and check its refusal.
    // Why: The refusal names the unrecognized scenario.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await run('unknown-scenario', context, process);
    // ```
    let run_error = run("unknown-scenario", context, &process)
        .await
        .expect_err("an unknown workload scenario is refused");
    assert!(run_error.contains("unknown-scenario"));
}
