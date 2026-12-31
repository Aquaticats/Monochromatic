//! Give the Rust checker exactly the facts observed by each running TypeScript scenario.
//! Reading the report alone would miss reversed booleans and fields the report never prints.

use monochromatic_empty_home as _;

use git_policy_cli_e2e::commit_invariants_checker::check_invariants;
use git_policy_cli_e2e::commit_invariants_observation::{
    RunObservation,
    Violation,
};
use git_policy_cli_e2e::commit_invariants_verdict::judge;
use git_policy_cli_e2e::concurrent_catalog_scenario_catalog::scenario_catalog;
use git_policy_cli_e2e::concurrent_catalog_scenario_types::{
    ScenarioGitFit,
    scenario_git_fit,
};
use serde::Deserialize;
use std::path::Path;

/// One observed run and its complete output before positive-control inversion.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RecordedScenario {
    /// Names are checked in order so a duplicate cannot stand in for a different scenario.
    name: String,
    /// All inputs to the shared invariant checker.
    observation: RunObservation,
    /// The type,
    /// subject and detail of each violation in the original order.
    violations: Vec<Violation>,
}

/// The Git version selects the applicable cases independently of the saved rows.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Capture {
    seed: u32,
    git_version: String,
    cases: Vec<RecordedScenario>,
}

/// A single capture contains every applicable scenario and a real planted failure.
fn replay(seed: u32) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/concurrent-commit-suite/observations")
        .join(format!("seed-{seed}.json"));
    let bytes = std::fs::read(path).expect("recorded TypeScript inputs");
    let capture: Capture =
        serde_json::from_slice(&bytes).expect("the checker can read every observed field");
    assert_eq!(capture.seed, seed);
    let mut rows = capture.cases.into_iter();
    let mut caught_control = false;
    for definition in scenario_catalog() {
        if let ScenarioGitFit::Skipped(_) = scenario_git_fit(&definition, &capture.git_version) {
            continue;
        }
        let row = rows
            .next()
            .expect("every applicable scenario has a capture");
        assert_eq!(row.name, definition.name);
        let violations = check_invariants(&row.observation);
        assert_eq!(violations, row.violations, "seed {seed}, {}", row.name);
        let verdict = judge(&definition.verdict_definition(), &violations);
        assert!(verdict.passed, "seed {seed}, {}: {verdict:?}", row.name);
        if definition.expected_violations.is_some() {
            assert!(
                !violations.is_empty(),
                "the planted changes must be visible"
            );
            caught_control = true;
        }
    }
    assert!(
        caught_control,
        "every reference run must exercise a planted failure"
    );
    assert!(rows.next().is_none(), "no duplicate or unlisted capture");
}

/// The owner selected both unsigned boundaries and the original reference seed.
#[test]
fn the_lowest_seed_keeps_every_observed_invariant() {
    replay(u32::MIN);
}

/// Preserve the seed which uncovered the original missing push report.
#[test]
fn the_reference_seed_keeps_every_observed_invariant() {
    const REFERENCE_SEED: u32 = 1;
    replay(REFERENCE_SEED);
}

/// The upper bound must remain an unsigned value through parsing and comparison.
#[test]
fn the_highest_seed_keeps_every_observed_invariant() {
    replay(u32::MAX);
}
