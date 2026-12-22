//! What:
//!  Captured workload state and rejection controls.
//! Why:
//!  Workload replay must match the TypeScript expectations,
//!  ledger records,
//!  final files and process invocations for every scenario and owner seed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // captured workload state replay
//! ```

use super::connection::RunningConnectionWait;
use super::rejection_tests::{
    FixtureRejectionSetup,
    apply_rejection_setup,
};
use super::test_support::connection_support::ImmediateSettledConnection;
use super::test_support::fixture_support::{
    FixtureFile,
    FixtureInvocation,
    FixtureLedger,
    create_fixture_layout,
    parse_fixture,
    parse_repository_options,
};
use super::test_support::normalization_support::{
    normalized_fixture_ledger,
    normalized_invocations,
    snapshot_fixture_files,
    sort_invocations_by_json,
};
use super::test_support::process_support::NativeWorkerProcess;
use super::{
    repository_options,
    run_with_connection,
};
use crate::concurrent_catalog_scenario_types::{
    Expectations,
    ScenarioContext,
};
use crate::concurrent_report_ledger::{
    create_ledger,
    workload_digest,
};
use crate::concurrent_worker_test_support::{
    fresh_root,
    normalize_root,
};
use crate::seeded_random::{
    SeededRandom,
    derive_seed_from_number,
};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

/// What:
///  Names whose captured rows sort labels and invocations.
/// Why:
///  Those scenarios start several writes or path captures through Promise.all in TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNORDERED_INVOCATION_NAMES = new Set(['baseline-index-commit', 'concurrent-disjoint-paths', 'concurrent-trace-replay']);
/// ```
const UNORDERED_INVOCATION_NAMES: [&str; 3] = [
    "baseline-index-commit",
    "concurrent-disjoint-paths",
    "concurrent-trace-replay",
];
/// What:
///  Names whose captured attempts and auxiliaries sort by label.
/// Why:
///  Concurrent lanes settle in completion order and rejection rows may stop at any lane.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONCURRENT_NAMES = new Set(['concurrent-disjoint-paths', 'concurrent-trace-replay']);
/// ```
const CONCURRENT_NAMES: [&str; 2] = [
    "concurrent-disjoint-paths",
    "concurrent-trace-replay",
];

/// What:
///  Whether a scenario name is in one fixed slice.
/// Why:
///  Normalization choices read this named check without retyping the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// names.includes(name)
/// ```
fn contains_name(
    names: &[&str],
    name: &str,
) -> bool {
    // What: Visit each listed scenario name.
    // Why: The slices hold fixed names and exact equality is enough.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of names) if (entry === name) return true;
    // ```
    for entry in names {
        if *entry == name {
            return true;
        }
    }
    return false;
}

/// What:
///  Parse the captured expectations list from a fixture row.
/// Why:
///  Expectation observation field names match the fixture's camelCase JSON shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const expectations: Expectations = row.expectations;
/// ```
fn expectations_of(value: &Value) -> Expectations {
    return serde_json::from_value(value.clone())
        .expect("the captured expectations deserialize");
}

/// What:
///  Parse the captured ledger record from a fixture row.
/// Why:
///  The typed record drives equality comparison against the actual ledger.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ledger: FixtureLedger = row.ledger;
/// ```
fn ledger_of(value: &Value) -> FixtureLedger {
    return serde_json::from_value(value.clone())
        .expect("the captured ledger deserializes");
}

/// What:
///  Parse the captured final file list from a fixture row.
/// Why:
///  Final path states and lengths are compared against the actual worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const files: FixtureFile[] = row.files;
/// ```
fn files_of(value: &Value) -> Vec<FixtureFile> {
    return serde_json::from_value(value.clone())
        .expect("the captured files deserialize");
}

/// What:
///  Parse the captured invocation list from a fixture row.
/// Why:
///  Process arguments,
///  directory and environment are compared against native stand-in recordings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const invocations: FixtureInvocation[] = row.invocations;
/// ```
fn invocations_of(value: &Value) -> Vec<FixtureInvocation> {
    return serde_json::from_value(value.clone())
        .expect("the captured invocations deserialize");
}

/// What:
///  Compare actual output with one captured row.
/// Why:
///  Happy and rejected rows assert the same record fields,
///  with rust filesystem error wording normalized to its OS error number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(actual).toEqual(expected);
/// ```
fn assert_row_matches(
    row: &Value,
    result: &Result<Expectations, String>,
    repository: &super::test_support::fixture_support::FixtureLayout,
    process: &NativeWorkerProcess,
    ledger_snapshot: &crate::concurrent_report_ledger_model::LedgerSnapshot,
) {
    // What: Read the scenario name and owner seed for labels.
    // Why: Failure messages identify the exact fixture row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const label = `${row.name} seed ${row.seed}`;
    // ```
    let name: &str = row["name"].as_str().expect("row name is text");
    let seed: f64 = row["seed"].as_f64().expect("row seed is numeric");
    let label: String = format!("{name} seed {seed}");
    let root: &Path = repository.repository.root.as_path();
    // What: Branch between a rejected row and a returned expectation row.
    // Why: The capture stores one of `error` or `expectations`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (row.error !== undefined) { ... } else { ... }
    // ```
    if !row["error"].is_null() {
        // What: Expect the Rust entry to return a failure message.
        // Why: A rejected fixture row must never become a silent success.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(result).toBeInstanceOf(Error);
        // ```
        let message: &str = match result {
            Ok(_) => panic!("{label}: expected a rejection"),
            Err(error) => error.as_str(),
        };
        // What: Read the captured Node error class and code.
        // Why: Filesystem rejections compare OS error number rather than Node wording.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const capturedCode = row.error.code;
        // ```
        let captured_message: String = normalize_root(
            row["error"]["message"]
                .as_str()
                .expect("error message is text"),
            root,
        );
        let captured_code: Option<&str> = row["error"]["code"].as_str();
        if captured_code == Some("EISDIR") {
            assert!(
                message.contains("os error 21") || message.contains("Is a directory"),
                "{label}: expected a directory error, got {message}"
            );
        } else {
            assert_eq!(
                normalize_root(message, root),
                captured_message,
                "{label} rejection message"
            );
        }
    } else {
        // What: Expect the Rust entry to return the captured expectations.
        // Why: Happy rows return the same name,
        //  holds flag and detail.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(result).toEqual(row.expectations);
        // ```
        let actual: &Expectations = match result {
            Ok(value) => value,
            Err(error) => panic!("{label}: unexpected rejection {error}"),
        };
        let expected: Expectations = expectations_of(&row["expectations"]);
        assert_eq!(*actual, expected, "{label} expectations");
    }
    // What: Compare the normalized ledger record.
    // Why: Worktree writes,
    //  staged markers,
    //  attempts and auxiliaries must match the captured state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(normalizeLedger(ledger.snapshot())).toEqual(row.ledger);
    // ```
    let sort_labels: bool =
        contains_name(&CONCURRENT_NAMES, name) || !row["error"].is_null();
    let actual_ledger: FixtureLedger =
        normalized_fixture_ledger(ledger_snapshot, root, sort_labels);
    let expected_ledger: FixtureLedger = ledger_of(&row["ledger"]);
    assert_eq!(actual_ledger, expected_ledger, "{label} ledger");
    // What: Compare the captured workload digest formula over recorded attempts.
    // Why: It proves the digest input matches the fixture even before live service comparison.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(workloadDigest(ledger.snapshot().attempts)).toBe(row.workload);
    // ```
    assert_eq!(
        workload_digest(ledger_snapshot.attempts.as_slice()),
        row["workload"].as_str().expect("row workload is text"),
        "{label} workload digest"
    );
    // What: Compare final worktree files with captured path states.
    // Why: The workload's written and seeded bytes must remain at the captured paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(await snapshotFiles(worktree)).toEqual(row.files);
    // ```
    let actual_files: Vec<FixtureFile> = snapshot_fixture_files(repository.worktree.as_path())
        .expect("the final fixture files are readable");
    assert_eq!(
        actual_files,
        files_of(&row["files"]),
        "{label} final files"
    );
    // What: Compare recorded process invocations with captured rows.
    // Why: Arguments,
    //  directory and complete environment prove the workload drove the worker boundary correctly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(normalizedInvocations(process, root)).toEqual(row.invocations);
    // ```
    let mut actual_invocations: Vec<FixtureInvocation> =
        normalized_invocations(process, root);
    if contains_name(&UNORDERED_INVOCATION_NAMES, name) {
        sort_invocations_by_json(&mut actual_invocations);
    }
    assert_eq!(
        actual_invocations,
        invocations_of(&row["invocations"]),
        "{label} invocations"
    );
}

/// What:
///  Run one fixture row with its captured rejection setup.
/// Why:
///  Happy rows need no mutation while rejection rows recreate the captured filesystem or switch state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runFixtureCase(row, rejectionSetup)
/// ```
pub(super) fn run_fixture_case(
    row: &Value,
    setup: Option<&FixtureRejectionSetup>,
) {
    // What: Read the scenario name,
    //  owner seed,
    //  label and captured repository options.
    // Why: The public options entry and workload context derive from those inputs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { name, seed, label, options } = row;
    // ```
    let name: &str = row["name"].as_str().expect("row name is text");
    let seed: f64 = row["seed"].as_f64().expect("row seed is numeric");
    let label: &str = row["label"].as_str().expect("row label is text");
    let captured_options: Value = if row.get("options").is_some() {
        row["options"].clone()
    } else {
        // What: Reuse the matching captured option row for workload cases.
        // Why: Workload rows omit options to keep the fixture compact.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // optionsFor(name, seed)
        // ```
        option_value_for(name, seed)
    };
    let options = parse_repository_options(&captured_options);
    // What: Build the fixture layout with any captured rejection environment.
    // Why: Invocations include complete isolated environments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const extraEnv = setup?.extraEnv ?? {};
    // const layout = await createFixtureLayout(root, options, extraEnv);
    // ```
    let extra_env: BTreeMap<String, String> = match setup {
        Some(setup_value) => setup_value.extra_env.clone(),
        None => BTreeMap::new(),
    };
    let root = fresh_root("workload-standard-commits-");
    let mut layout = create_fixture_layout(root.path(), &options, &extra_env)
        .expect("the fixture layout is created");
    // What: Apply the rejection's filesystem or wrapper-path mutation.
    // Why: Each rejected row recreates the captured failing condition.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (setup !== undefined) await setup.apply(layout);
    // ```
    if let Some(setup_value) = setup {
        apply_rejection_setup(setup_value, &mut layout, root.path());
    }
    // What: Build the native process stand-in with configured fixture failure switches.
    // Why: Matching process behavior is needed for both successful and rejected rows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const process = new NativeWorkerProcess({ ... });
    // ```
    let (fail_realgit, missing_wrapper): (Option<&str>, bool) = match setup {
        Some(setup_value) => (
            setup_value.fail_realgit,
            setup_value.missing_wrapper,
        ),
        None => (None, false),
    };
    let process = NativeWorkerProcess::fixture(
        fail_realgit,
        false,
        missing_wrapper,
    );
    // What: Derive the workload random source and build a fresh ledger.
    // Why: The suite forks workload from the scenario root seed for this label.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const workloadRandom = createSeededRandom(deriveSeed({ seed, label })).fork('workload');
    // const ledger = createLedger();
    // ```
    let root_seed: u32 = derive_seed_from_number(seed, label);
    let mut workload_random: SeededRandom = SeededRandom::new(root_seed).fork("workload");
    let mut ledger = create_ledger();
    let trace = super::test_support::fixture_support::tracked_trace();
    let connection: ImmediateSettledConnection = ImmediateSettledConnection;
    // What: Build the scenario context over the concrete fixture repository.
    // Why: The public workload entry takes this exact context type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const context = { repository, ledger, random: workloadRandom, trace, gitVersion: '2.56.1' };
    // ```
    let context = ScenarioContext {
        repository: &layout.repository,
        ledger: &mut ledger,
        random: &mut workload_random,
        trace: &trace,
        git_version: "2.56.1",
    };
    // What: Run the scenario through the public entry with the explicit connection observer.
    // Why: Fixture replay observes immediate settlement like the captured stand-in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = await runWithConnection(name, context, process, connection);
    // ```
    let result = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("the fixture runtime builds")
        .block_on(run_with_connection(
            name,
            context,
            &process,
            &connection as &dyn RunningConnectionWait,
        ));
    let snapshot = ledger.snapshot();
    // What: Compare every returned and recorded field with the captured row.
    // Why: One assertion path covers happy rows and all rejection cases.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(actual).toEqual(row);
    // ```
    assert_row_matches(
        row,
        &result,
        &layout,
        &process,
        &snapshot,
    );
    // What: Also check repository options through the public entry for option fixture rows.
    // Why: Option rows include options inside the row and must match the option builder too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (row.options !== undefined) expect(repository_options(name, random)).toEqual(options);
    // ```
    if row.get("options").is_some() {
        let mut mutable_random: SeededRandom =
            SeededRandom::new(root_seed).fork("repository");
        let built = repository_options(name, &mut mutable_random)
            .expect("the fixture option scenario name is known");
        assert_eq!(built, options, "{name} seed {seed} options");
    }
}

/// What:
///  Look up one captured repository option object for a scenario and seed.
/// Why:
///  Workload rows reuse the option oracle instead of duplicating seed bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// optionsRows.find(row => row.name === name && row.seed === seed).options
/// ```
fn option_value_for(
    name: &str,
    seed: f64,
) -> Value {
    // What: Parse the committed repository option fixture.
    // Why: Its rows hold the exact captured options for all assigned scenarios.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = JSON.parse(await readFile('repository_options.json', 'utf8'));
    // ```
    let fixture: Value = parse_fixture(include_str!(
        "../fixtures/workload-standard-commits/repository_options.json"
    ));
    let rows = fixture["rows"].as_array().expect("repository option rows are a list");
    // What: Find the row matching both scenario name and seed.
    // Why: Options depend on both the path list and seeded bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const row = rows.find(row => row.name === name && row.seed === seed);
    // ```
    for row in rows {
        if row["name"].as_str() == Some(name)
            && row["seed"].as_f64() == Some(seed)
        {
            return row["options"].clone();
        }
    }
    panic!("no captured repository options for {name} seed {seed}");
}

/// What:
///  Replay every captured repository option row through the public option entry.
/// Why:
///  The option fixture pins seeds,
///  defaults and exact seed bytes for all assigned scenarios.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // repository options replay
/// ```
#[test]
fn captured_repository_option_rows_match_public_entry() {
    // What: Parse the committed repository option fixture.
    // Why: It holds one row per scenario and owner seed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = JSON.parse(await readFile('repository_options.json', 'utf8'));
    // ```
    let fixture: Value = parse_fixture(include_str!(
        "../fixtures/workload-standard-commits/repository_options.json"
    ));
    let rows = fixture["rows"].as_array().expect("repository option rows are a list");
    for row in rows {
        // What: Read scenario name,
        //  seed,
        //  label and expected options.
        // Why: The public entry is called with the same derived repository fork.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { name, seed, label } = row;
        // ```
        let name: &str = row["name"].as_str().expect("row name is text");
        let seed: f64 = row["seed"].as_f64().expect("row seed is numeric");
        let label: &str = row["label"].as_str().expect("row label is text");
        let root_seed: u32 = derive_seed_from_number(seed, label);
        let mut repository_random: SeededRandom =
            SeededRandom::new(root_seed).fork("repository");
        // What: Build options through the public entry and compare every field.
        // Why: This is the repository seed oracle the runtime will call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(repository_options(name, repositoryRandom)).toEqual(parseRepositoryOptions(row.options));
        // ```
        let actual = repository_options(name, &mut repository_random)
            .expect("the captured option scenario is known");
        let expected = parse_repository_options(&row["options"]);
        assert_eq!(actual, expected, "{name} seed {seed} options");
    }
}

/// What:
///  Replay every captured happy workload row through the public entry.
/// Why:
///  Expectations,
///  ledger,
///  final worktree states and invocations must match TypeScript for all scenarios and seeds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // workload run replay
/// ```
#[test]
fn captured_workload_rows_match_public_entry() {
    // What: Parse the committed workload run fixture.
    // Why: It holds every assigned scenario at each owner seed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = JSON.parse(await readFile('workload_runs.json', 'utf8'));
    // ```
    let fixture: Value = parse_fixture(include_str!(
        "../fixtures/workload-standard-commits/workload_runs.json"
    ));
    let rows = fixture["rows"].as_array().expect("workload rows are a list");
    for row in rows {
        run_fixture_case(row, None);
    }
}

/// What:
///  Parse the tracked trace and confirm conversion succeeds in fixture tests.
/// Why:
///  Trace workload replay depends on the committed miner trace and its boundary conversion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assertCommitShapeTrace(JSON.parse(await readFile('commit-shape-trace.json', 'utf8')))
/// ```
#[test]
fn tracked_trace_converts_for_workload_replay() {
    // What: Load and convert the tracked trace.
    // Why: The trace workloads receive the miner document from the scenario context.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trace = assertCommitShapeTrace(JSON.parse(await readFile('commit-shape-trace.json', 'utf8')));
    // ```
    let trace = super::test_support::fixture_support::tracked_trace();
    let replay = super::trace_scenarios::replay_trace_of(&trace);
    assert_eq!(
        replay.commits.len(),
        trace.commits.len(),
        "the converted trace keeps every commit"
    );
}
