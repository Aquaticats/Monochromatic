//! What:
//!  Captured-reference controls for the client death workload metadata and repository options.
//! Why:
//!  The committed TypeScript corpus pins scenario rows and seeded repository options before any Rust port.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // controls over fixtures/workload-client-death/workload-client-death.json
//! ```

/// Import the shared fixture loader.
/// What:
///     `fixture` parses the committed corpus once per call.
/// Why:
///     Every control reads the same durable reference file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile('fixtures/workload-client-death/workload-client-death.json', 'utf8'))
/// ```
use crate::workload_client_death_test_support::fixture;
/// Import the catalog and replay plumbing types.
/// What:
///     `scenario_catalog` supplies the Rust catalog rows and `ReplayPlumbingDependency` parses fixture text.
/// Why:
///     Metadata controls compare captured rows with the existing catalog module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SCENARIO_CATALOG } from './scenario-catalog-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_catalog_git_version::ReplayPlumbingDependency;
use git_policy_cli_e2e::concurrent_catalog_scenario_catalog::scenario_catalog;
/// Import captured bytes.
/// What:
///     `CapturedBytes` parses captured Buffer JSON.
/// Why:
///     The fixture stores seed file bytes in the Node Buffer wire shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.from(data)
/// ```
use git_policy_cli_e2e::concurrent_report_ledger_model::CapturedBytes;
/// Import seeded random derivation.
/// What:
///     `SeededRandom` and `derive_seed_from_number` reproduce the suite's scenario fork.
/// Why:
///     Repository option cases record scenario and repository seeds beside their expected options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createSeededRandom(deriveSeed({ seed, label: `${name}@2.56.1` })).fork('repository')
/// ```
use git_policy_cli_e2e::seeded_random::{
    SeededRandom,
    derive_seed_from_number,
};
/// Import the ported workload API.
/// What:
///     `repository_options`,
/// `KillPoint`,
/// `OUTCOMES` and `VictimOutcome` are under test.
/// Why:
///     Option capture and kill point rules live in the module under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OUTCOMES } from './scenario-sigkill-fixture-the-kill-points.ts';
/// ```
use git_policy_cli_e2e::workload_client_death::{
    KillPoint,
    OUTCOMES,
    VictimOutcome,
    repository_options,
};
/// Import serde's Deserialize derive and JSON value.
/// What:
///     `Deserialize` reads expected option rows and `Value` reads the fixture tree.
/// Why:
///     Expected repository options have exact typed fields and Buffer bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
use serde::Deserialize;
use serde_json::Value;
/// Import the ordered map type.
/// What:
///     `BTreeMap` holds the actual kill point word rows.
/// Why:
///     The captured outcome table compares by point name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const actual = new Map();
/// ```
use std::collections::BTreeMap;

/// What:
///  One captured expected repository option record.
/// Why:
///  Fixture rows carry camelCase field names and Node Buffer bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ExpectedOptions = { worktree; hooks; hookEvents; hookMode?; signing; editorTrailer?; afterCommitRecords?; seedFiles };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ExpectedOptions {
    /// Worktree kind word.
    worktree: String,
    /// Hook source word.
    hooks: String,
    /// Hook event words in order.
    hook_events: Vec<String>,
    /// Optional hook mode word.
    #[serde(default)]
    hook_mode: Option<String>,
    /// Whether signing is enabled.
    signing: bool,
    /// Optional editor trailer flag.
    #[serde(default)]
    editor_trailer: Option<bool>,
    /// Optional after-commit records flag.
    #[serde(default)]
    after_commit_records: Option<bool>,
    /// Seed files with exact path and bytes.
    seed_files: Vec<ExpectedSeedFile>,
}

/// What:
///  One captured seed file row.
/// Why:
///  The path and exact Node Buffer bytes are compared with generated seed files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { path: string; bytes: Buffer }
/// ```
#[derive(Debug, Deserialize)]
struct ExpectedSeedFile {
    /// Repository-relative path.
    path: String,
    /// Exact captured bytes.
    bytes: CapturedBytes,
}

/// What:
///  Compare every captured scenario metadata row with the existing catalog.
/// Why:
///  The workload port must keep the catalog names,
///  summaries and Git requirements unchanged.
#[test]
fn metadata_and_source_revision_match_capture() {
    let root: Value = fixture();
    assert_eq!(root["schemaVersion"].as_u64(), Some(1));
    let revision = root["source"]["revision"]
        .as_str()
        .expect("the fixture records its revision");
    assert_eq!(revision, "63a2f3e1edf08e978d3cb8f015de90bc5863381d");
    let files = root["source"]["files"]
        .as_array()
        .expect("the fixture names its source files");
    assert!(files.iter().any(|file| return file.as_str()
        == Some("package/git-policy/cli/e2e/scenario-sigkill-fixture-the-kill-points.ts")));
    assert!(
        !root["normalization"]["note"]
            .as_str()
            .unwrap_or("")
            .is_empty()
    );
    let catalog = scenario_catalog();
    let rows = root["scenarios"]
        .as_array()
        .expect("scenario rows are a list");
    for row in rows {
        let name = row["name"].as_str().expect("a scenario row names itself");
        let definition = catalog
            .iter()
            .find(|entry| return entry.name.as_str() == name)
            .expect("the captured scenario is in the Rust catalog");
        assert_eq!(
            definition.group.as_str(),
            row["group"].as_str().expect("group")
        );
        assert_eq!(
            definition.summary.as_str(),
            row["summary"].as_str().expect("summary")
        );
        assert_eq!(
            definition.minimum_git.as_deref(),
            row.get("minimumGit").and_then(Value::as_str)
        );
        let expected_plumbing: Option<ReplayPlumbingDependency> =
            row.get("replayPlumbing").map(|value| {
                return serde_json::from_value(value.clone()).expect("replay plumbing word parses");
            });
        assert_eq!(definition.replay_plumbing, expected_plumbing);
        let expected_violations: Option<Vec<String>> = row.get("expectedViolations").map(|value| {
            return serde_json::from_value(value.clone()).expect("violation names parse");
        });
        assert_eq!(definition.expected_violations, expected_violations);
    }
}

/// What:
///  Check the captured kill point outcome table and worker jitter value.
/// Why:
///  Members of the kill point union and their allowed landed counts are part of the port contract.
#[test]
fn kill_point_outcomes_and_jitter_match_capture() {
    let root: Value = fixture();
    let rows = root["killPointOutcomes"]
        .as_object()
        .expect("kill point outcomes are an object");
    let mut actual: BTreeMap<String, String> = BTreeMap::new();
    for (point, outcome) in OUTCOMES {
        let _previous = actual.insert(point.as_str().to_owned(), outcome.as_str().to_owned());
    }
    assert_eq!(actual.len(), rows.len());
    for (point, outcome) in rows {
        assert_eq!(actual.get(point).map(String::as_str), outcome.as_str());
    }
    assert_eq!(root["maxJitterMs"].as_f64(), Some(40.0));
    assert_eq!(KillPoint::AfterLanding.outcome(), VictimOutcome::Landed);
    assert_eq!(KillPoint::Offset.outcome(), VictimOutcome::Either);
}

/// What:
///  Compare every captured repository option case with the Rust repository option builder.
/// Why:
///  The suite's exact scenario and repository generator forks must produce identical setup choices and bytes.
#[test]
fn repository_options_match_captured_cases() {
    let root: Value = fixture();
    let document = &root["repositoryOptions"];
    let git_version = document["gitVersion"].as_str().expect("git version");
    let cases = document["cases"]
        .as_array()
        .expect("option cases are a list");
    assert!(!cases.is_empty());
    for case in cases {
        let scenario = case["scenario"].as_str().expect("case scenario name");
        let run_seed = case["runSeed"].as_u64().expect("run seed is unsigned");
        let expected_scenario_seed = case["scenarioSeed"]
            .as_u64()
            .expect("scenario seed is unsigned");
        let expected_repository_seed = case["repositorySeed"]
            .as_u64()
            .expect("repository seed is unsigned");
        let derived: u32 =
            derive_seed_from_number(run_seed as f64, format!("{scenario}@{git_version}"));
        assert_eq!(
            u64::from(derived),
            expected_scenario_seed,
            "scenario seed for {scenario} run seed {run_seed}"
        );
        let scenario_random: SeededRandom = SeededRandom::new(derived);
        let mut repository_random: SeededRandom = scenario_random.fork("repository");
        assert_eq!(
            u64::from(repository_random.seed_u32()),
            expected_repository_seed,
            "repository seed for {scenario} run seed {run_seed}"
        );
        let actual = repository_options(scenario, &mut repository_random)
            .expect("the assigned scenario builds repository options");
        let expected: ExpectedOptions = serde_json::from_value(case["expected"].clone())
            .expect("expected repository options parse");
        assert_eq!(
            actual.worktree.as_str(),
            expected.worktree.as_str(),
            "{scenario} {run_seed}"
        );
        assert_eq!(
            actual.hooks.as_str(),
            expected.hooks.as_str(),
            "{scenario} {run_seed}"
        );
        let events: Vec<String> = actual
            .hook_events
            .iter()
            .map(|event| return event.word().to_owned())
            .collect();
        assert_eq!(events, expected.hook_events, "{scenario} {run_seed}");
        assert_eq!(
            actual.hook_mode.map(|mode| return mode.as_str().to_owned()),
            expected.hook_mode,
            "{scenario} {run_seed}"
        );
        assert_eq!(actual.signing, expected.signing, "{scenario} {run_seed}");
        assert_eq!(
            actual.editor_trailer, expected.editor_trailer,
            "{scenario} {run_seed}"
        );
        assert_eq!(
            actual.after_commit_records, expected.after_commit_records,
            "{scenario} {run_seed}"
        );
        assert_eq!(
            actual.seed_files.len(),
            expected.seed_files.len(),
            "{scenario} {run_seed}"
        );
        for (file, expected_file) in actual.seed_files.iter().zip(expected.seed_files.iter()) {
            assert_eq!(file.path, expected_file.path, "{scenario} {run_seed}");
            assert_eq!(
                file.bytes.as_slice(),
                expected_file.bytes.as_slice(),
                "{scenario} {run_seed} seed bytes for {}",
                expected_file.path
            );
        }
    }
}

/// What:
///  Reject names outside the module and names owned by other workload groups.
/// Why:
///  The entry point must never hand default options or an empty workload to another group's scenario.
#[test]
fn unknown_scenario_names_are_rejected() {
    let root: Value = fixture();
    let mut random = SeededRandom::new(0);
    let mut names: Vec<String> = vec![
        String::from(""),
        String::from("missing-scenario"),
        String::from("baseline-explicit-commit"),
    ];
    for value in root["unsupportedScenarioNames"]
        .as_array()
        .expect("unsupported names are a list")
    {
        names.push(value.as_str().expect("unsupported name is text").to_owned());
    }
    for name in names {
        let error = repository_options(name.as_str(), &mut random)
            .expect_err("an unknown scenario name is rejected");
        assert!(error.contains(name.as_str()), "error names {name}: {error}");
    }
}
