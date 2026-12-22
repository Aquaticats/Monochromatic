//! What:
//!  Expectation controls for conflicting wrapper exits across the standard workloads.
//! Why:
//!  Trace sequential and disjoint workloads accept only zero exits,
//!  while concurrent trace replay accepts a reported replay conflict,
//!  and one planted fail-all conflict distinguishes those predicates.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // allSucceeded versus landedOrConflicted workload controls
//! ```

use super::connection::RunningConnectionWait;
use super::test_support::connection_support::ImmediateSettledConnection;
use super::test_support::fixture_support::{
    create_fixture_layout,
    parse_fixture,
    parse_repository_options,
    tracked_trace,
};
use super::test_support::process_support::NativeWorkerProcess;
use super::run_with_connection;
use crate::concurrent_catalog_scenario_types::{
    Expectations,
    ScenarioContext,
};
use crate::concurrent_report_ledger::create_ledger;
use crate::concurrent_repository_model::RepositoryOptions;
use crate::concurrent_worker_test_support::fresh_root;
use crate::seeded_random::{
    SeededRandom,
    derive_seed_from_number,
};
use serde_json::Value;

/// What:
///  Look up captured repository options for one scenario and owner seed.
/// Why:
///  The workload controls start from the same seed paths and bytes the fixture captures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// optionsRows.find(row => row.name === name && row.seed === seed).options
/// ```
fn options_for(
    name: &str,
    seed: f64,
) -> RepositoryOptions {
    // What: Parse the captured repository option fixture.
    // Why: It holds the exact seed files for this scenario and seed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = JSON.parse(await readFile('repository_options.json', 'utf8'));
    // ```
    let fixture: Value = parse_fixture(include_str!(
        "../fixtures/workload-standard-commits/repository_options.json"
    ));
    let rows = fixture["rows"]
        .as_array()
        .expect("repository option rows are a list");
    // What: Find the matching row.
    // Why: Each scenario and seed pair has its own captured seed files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const row = rows.find(row => row.name === name && row.seed === seed);
    // ```
    for row in rows {
        if row["name"].as_str() == Some(name)
            && row["seed"].as_f64() == Some(seed)
        {
            return parse_repository_options(&row["options"]);
        }
    }
    panic!("no captured options for {name} seed {seed}");
}

/// What:
///  Run one scenario with every wrapper commit answering a reported replay conflict.
/// Why:
///  This distinguishes the zero-exit-only expectation from the landed-or-conflicted one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runWithConnection(name, context, conflictingProcess, connection)
/// ```
fn run_with_conflicting_commits(
    name: &str,
) -> (Result<Expectations, String>, usize) {
    // What: Read the fixture seed and options for the scenario.
    // Why: The context label and seed files must match the owner seed zero capture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const options = optionsFor(name, 0);
    // ```
    let seed: f64 = 0.0;
    let label: String = format!("{name}@2.56.1");
    let options: RepositoryOptions = options_for(name, seed);
    // What: Build a disposable layout and context for the scenario.
    // Why: The public entry takes a concrete repository and context.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const layout = await createFixtureLayout(root, options, {});
    // ```
    let root = fresh_root("workload-standard-commits-expectation-");
    let layout = create_fixture_layout(
        root.path(),
        &options,
        &std::collections::BTreeMap::new(),
    )
    .expect("the expectation fixture layout is created");
    let root_seed: u32 = derive_seed_from_number(seed, label.as_str());
    let mut workload_random: SeededRandom =
        SeededRandom::new(root_seed).fork("workload");
    let mut ledger = create_ledger();
    let trace = tracked_trace();
    let context = ScenarioContext {
        repository: &layout.repository,
        ledger: &mut ledger,
        random: &mut workload_random,
        trace: &trace,
        git_version: "2.56.1",
    };
    // What: Configure every wrapper commit to exit 1 with a replay-conflict finding.
    // Why: The process stand-in names a selected path in the finding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const process = new NativeWorkerProcess().withConflictingCommits();
    // ```
    let process = NativeWorkerProcess::trace().with_conflicting_commits();
    let connection = ImmediateSettledConnection;
    // What: Run the workload with the explicit immediate connection observer.
    // Why: The trace workloads need a connection observer to release capture claims.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = await runWithConnection(name, context, process, connection);
    // ```
    let result = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("the expectation runtime builds")
        .block_on(run_with_connection(
            name,
            context,
            &process,
            &connection as &dyn RunningConnectionWait,
        ));
    let attempt_count: usize = ledger.snapshot().attempts.len();
    return (result, attempt_count);
}

/// What:
///  Check conflicting exits are rejected outside concurrent trace replay and accepted inside it.
/// Why:
///  The scenario definitions choose different expectation helpers for identical attempts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // allSucceeded vs landedOrConflicted
/// ```
#[test]
fn conflicting_exits_distinguish_zero_only_workloads_from_landed_or_conflicted_replay() {
    // What: Run the sequential trace workload with every commit reporting a conflict.
    // Why: It requires every commit to exit zero,
    //  so the expectation must fail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [baseline] = runWithConflictingCommits('baseline-trace-sequential');
    // ```
    let (baseline, baseline_attempts) =
        run_with_conflicting_commits("baseline-trace-sequential");
    let baseline_expectations = baseline.expect("baseline trace returns expectations");
    assert!(baseline_attempts > 0, "the baseline attempted commits");
    assert_eq!(baseline_expectations.len(), 1);
    assert!(
        !baseline_expectations[0].holds,
        "the zero-only baseline rejects conflicting exits"
    );
    assert!(
        baseline_expectations[0]
            .detail
            .contains("concurrent-commit/replay-conflict"),
        "the detail shows the conflict finding: {}",
        baseline_expectations[0].detail
    );
    // What: Run the disjoint-path workload with every commit reporting a conflict.
    // Why: It also requires every commit to exit zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [disjoint] = runWithConflictingCommits('concurrent-disjoint-paths');
    // ```
    let (disjoint, disjoint_attempts) =
        run_with_conflicting_commits("concurrent-disjoint-paths");
    let disjoint_expectations =
        disjoint.expect("concurrent disjoint returns expectations");
    assert!(disjoint_attempts > 0, "the disjoint scenario attempted commits");
    assert_eq!(disjoint_expectations.len(), 1);
    assert!(
        !disjoint_expectations[0].holds,
        "the disjoint workload rejects conflicting exits"
    );
    // What: Run concurrent trace replay with every commit reporting a conflict.
    // Why: Its landed-or-conflicted expectation accepts those reported outcomes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [concurrent] = runWithConflictingCommits('concurrent-trace-replay');
    // ```
    let (concurrent, concurrent_attempts) =
        run_with_conflicting_commits("concurrent-trace-replay");
    let concurrent_expectations =
        concurrent.expect("concurrent trace returns expectations");
    assert!(
        concurrent_attempts > 0,
        "the concurrent trace scenario attempted commits"
    );
    assert_eq!(concurrent_expectations.len(), 1);
    assert_eq!(concurrent_expectations[0].name, "all-commits-succeed");
    assert!(
        concurrent_expectations[0].holds,
        "concurrent trace accepts reported conflicts: {}",
        concurrent_expectations[0].detail
    );
}
