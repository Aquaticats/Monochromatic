//! What:
//!  Repository option and current-service report controls for the amend and switch workloads.
//! Why:
//!  Captured option sets pin seeded files and overrides,
//!  while the existing suite reports pin live workload digests and exits.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // compare repositoryOptions and current-service report rows
//! ```

use crate::workload_amend_and_switch_support::fixture::{
    current_service_report,
    options_to_value,
    repository_options_fixture,
    scenario_random,
    workload_cases_fixture,
};
use git_policy_cli_e2e::concurrent_report_ledger::workload_digest;
use git_policy_cli_e2e::concurrent_report_ledger_model::AttemptRecord;
use git_policy_cli_e2e::seeded_random::SeededRandom;
use git_policy_cli_e2e::workload_amend_and_switch;
use serde_json::Value;

/// What:
///  Spell an exit code the way the TypeScript report string does.
/// Why:
///  Report exit rows use `label=number` text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${label}=${String(exitCode)}`
/// ```
fn exit_word(exit_code: f64) -> String {
    // What: Print integral exit codes without a decimal point.
    // Why: Report exits are 0,
    // 1 or other integer child statuses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return exitCode.fract() === 0 ? String(exitCode as i64) : String(exitCode);
    // ```
    if exit_code.fract() == 0.0 {
        return (exit_code as i64).to_string();
    }
    return exit_code.to_string();
}

/// Check every captured repository option set against the Rust option builder.
#[test]
fn repository_options_match_captured_cases() {
    // What: Load the captured option document.
    // Why: Its rows are the durable oracle for options and seeded seed files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const document = repositoryOptionsFixture();
    // ```
    let document: Value = repository_options_fixture();
    let git_version: &str = document["gitVersion"]
        .as_str()
        .expect("the options fixture names the Git version");
    let rows = document["rows"]
        .as_array()
        .expect("the options fixture rows are a list");
    for row in rows {
        // What: Read the scenario name and assigned seed.
        // Why: Both select the per-scenario generator fork.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const scenario = row.scenario; const seed = row.seed;
        // ```
        let scenario: &str = row["scenario"]
            .as_str()
            .expect("an option row names its scenario");
        let seed: f64 = row["seed"].as_f64().expect("an option row names its seed");
        // What: Derive the scenario source and its repository fork.
        // Why: The suite calls repository options with that exact fork.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const repositoryRandom = scenarioRandom(scenario, seed, gitVersion).fork('repository');
        // ```
        let random: SeededRandom = scenario_random(scenario, seed, git_version);
        let mut repository_random: SeededRandom = random.fork("repository");
        let expected_seed: f64 = row["generator"]["seed"]
            .as_f64()
            .expect("an option row names its repository fork seed");
        assert_eq!(
            repository_random.seed(),
            expected_seed,
            "{scenario} seed {seed} repository fork seed"
        );
        // What: Build actual options through the public Rust entry.
        // Why: This exercises the same call the lifecycle makes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const options = repository_options(scenario, repositoryRandom);
        // ```
        let options = workload_amend_and_switch::repository_options(
            scenario,
            &mut repository_random,
        )
        .expect("captured scenario options build");
        // What: Compare the exact JSON value including seed file bytes.
        // Why: Field presence and bytes are both part of the oracle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(optionsToValue(options)).toEqual(row.options);
        // ```
        let actual: Value = options_to_value(&options);
        assert_eq!(actual, row["options"], "{scenario} seed {seed} options");
    }
}

/// Check the public option entry rejects an unknown scenario name.
#[test]
fn repository_options_rejects_unknown_scenario_names() {
    // What: Build a fresh seeded source and call with an unknown name.
    // Why: Unknown names must not silently return defaults.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const random = createSeededRandom(0);
    // repositoryOptions('unknown', random);
    // ```
    let mut random: SeededRandom = SeededRandom::new(0);
    let error: String = workload_amend_and_switch::repository_options(
        "unlisted-amend-scenario",
        &mut random,
    )
    .expect_err("an unknown scenario name is rejected");
    assert!(
        error.contains("unlisted-amend-scenario"),
        "unknown name error {error:?} names the scenario"
    );
}

/// Check captured digests and exits against the existing current-service suite reports.
#[test]
fn captured_workload_digests_and_exits_match_current_service_reports() {
    // What: Load the captured workload cases.
    // Why: Each live-shaped success case maps to one report row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cases = workloadCasesFixture().cases;
    // ```
    let document: Value = workload_cases_fixture();
    let cases = document["cases"]
        .as_array()
        .expect("workload cases are a list");
    for case in cases {
        // What: Read the scenario,
        // seed,
        // mode and variant.
        // Why: Only live-shaped success cases have matching report rows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const scenario = case.scenario; const mode = case.mode;
        // ```
        let scenario: &str = case["scenario"]
            .as_str()
            .expect("a workload case names its scenario");
        let seed: u64 = case["seed"]
            .as_u64()
            .expect("a workload case names its seed");
        let mode: &str = case["mode"].as_str().expect("a workload case names its mode");
        let has_variant: bool = case.get("variant").is_some();
        if !case["rejection"].is_null() {
            continue;
        }
        if has_variant && !mode.starts_with("barrier") {
            continue;
        }
        // What: Deserialize the captured ledger attempts.
        // Why: The workload digest and exit comparison use typed attempt records.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const attempts = case.ledger.attempts;
        // ```
        let attempts: Vec<AttemptRecord> =
            serde_json::from_value(case["ledger"]["attempts"].clone())
                .expect("captured attempts parse");
        // What: Find the matching row in the existing current-service report.
        // Why: The reports are the live comparison oracle for these seeds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const row = report.rows.find((candidate) => candidate.scenario === scenario);
        // ```
        let report: Value = current_service_report(seed);
        let rows = report["rows"]
            .as_array()
            .expect("the report rows are a list");
        let row: &Value = rows
            .iter()
            .find(|candidate| {
                return candidate["scenario"].as_str() == Some(scenario);
            })
            .unwrap_or_else(|| {
                panic!("the seed {seed} report names scenario {scenario}");
            });
        assert_eq!(
            row["result"].as_str(),
            Some("PASS"),
            "{scenario} seed {seed} report result"
        );
        assert!(
            row["violations"]
                .as_array()
                .expect("report violations are a list")
                .is_empty(),
            "{scenario} seed {seed} report violations"
        );
        // What: Compare the captured workload digest with the live report prefix.
        // Why: Equal seeds must replay the same captured labels,
        // modes,
        // paths and bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(workloadDigest(attempts)).toBe(row.workload);
        // ```
        let digest: String = workload_digest(attempts.as_slice());
        let reported_prefix: &str = row["workload"]
            .as_str()
            .expect("a run row carries a workload prefix");
        assert!(
            digest.starts_with(reported_prefix),
            "{scenario} seed {seed} {mode} workload digest {digest} starts with {reported_prefix}"
        );
        // What: Compare the report exit rows with the captured attempt exits.
        // Why: The report keeps labels and exits;
        // completion order is not significant.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(new Set(actualExits)).toEqual(new Set(report.exits));
        // ```
        let mut actual_exits: Vec<String> = attempts
            .iter()
            .map(|attempt| {
                return format!(
                    "{}={}",
                    attempt.label,
                    exit_word(attempt.outcome.exit_code)
                );
            })
            .collect();
        actual_exits.sort();
        let mut reported_exits: Vec<String> =
            serde_json::from_value(row["exits"].clone()).expect("report exits are strings");
        reported_exits.sort();
        assert_eq!(
            actual_exits, reported_exits,
            "{scenario} seed {seed} {mode} report exits"
        );
    }
}
