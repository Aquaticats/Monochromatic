//! What:
//!  Captured-fixture controls for service-death repository options,
//!  definitions and lease constants.
//! Why:
//!  The TypeScript fork must select the same paths,
//!  bytes,
//!  offsets and metadata for the fixed seeds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(options).toEqual(captured.options)
//! ```

use super::workload_service_death::{
    CLAIM_LEASE_MS,
    CLAIM_RECOVERY_BUDGET_MS,
    CLAIM_RECOVERY_MARGIN_MS,
    FAULT_POINTS,
    FILE_BYTES,
    KILLED_SERVICE_AGENTS,
    SERVICE_KILL_WINDOW_MAX_MS,
    SERVICE_KILL_WINDOW_MIN_MS,
    repository_options,
    scenario_definitions,
};
use crate::concurrent_catalog_git_version::ReplayPlumbingDependency;
use crate::concurrent_catalog_scenario_types::SCENARIO_TIMEOUT_MS;
use crate::scenario_claim_settlement::claim_recovery_budget_fits;
use crate::seeded_random::{
    SeededRandom,
    derive_seed,
};
use crate::seeded_schedule::plan_fault_offset;
use crate::workload_service_death_fixture::{
    parse_options,
    repository_options_fixture,
};
use serde_json::Value;

/// Check the captured constants and registry metadata.
#[test]
fn constants_and_definitions_match_capture() {
    let root: Value = repository_options_fixture();
    assert_eq!(
        root["source"]["revision"].as_str(),
        Some("63a2f3e1edf08e978d3cb8f015de90bc5863381d")
    );
    let constants: &Value = &root["constants"];
    assert_eq!(constants["FILE_BYTES"].as_f64(), Some(FILE_BYTES));
    assert_eq!(
        constants["SERVICE_KILL_WINDOW"]["minMs"].as_f64(),
        Some(SERVICE_KILL_WINDOW_MIN_MS)
    );
    assert_eq!(
        constants["SERVICE_KILL_WINDOW"]["maxMs"].as_f64(),
        Some(SERVICE_KILL_WINDOW_MAX_MS)
    );
    assert_eq!(
        constants["KILLED_SERVICE_AGENTS"].as_f64(),
        Some(KILLED_SERVICE_AGENTS)
    );
    assert_eq!(constants["CLAIM_LEASE_MS"].as_u64(), Some(CLAIM_LEASE_MS));
    assert_eq!(
        constants["CLAIM_RECOVERY_MARGIN_MS"].as_u64(),
        Some(CLAIM_RECOVERY_MARGIN_MS)
    );
    assert_eq!(
        constants["CLAIM_RECOVERY_BUDGET_MS"].as_u64(),
        Some(CLAIM_RECOVERY_BUDGET_MS)
    );
    assert_eq!(
        CLAIM_RECOVERY_BUDGET_MS,
        CLAIM_LEASE_MS + CLAIM_RECOVERY_MARGIN_MS
    );
    assert_eq!(FAULT_POINTS.len(), 5);
    let definitions = scenario_definitions();
    assert_eq!(definitions.len(), 8);
    let cases = root["cases"]
        .as_array()
        .expect("captured option cases are a list");
    let first_seed: Vec<&Value> = cases
        .iter()
        .filter(|case| return case["seed"].as_u64() == Some(0))
        .collect();
    for (definition, case) in definitions.iter().zip(first_seed.iter()) {
        let expected: &Value = &case["definition"];
        assert_eq!(
            definition.name,
            expected["name"].as_str().expect("definition name")
        );
        assert_eq!(
            definition.summary,
            expected["summary"].as_str().expect("definition summary")
        );
        assert_eq!(definition.minimum_git, None);
        assert_eq!(
            definition.replay_plumbing,
            Some(ReplayPlumbingDependency::Unused)
        );
        assert_eq!(definition.expected_violations, None);
        let actual_value: Value = serde_json::to_value(definition).expect("definition serializes");
        assert_eq!(actual_value["group"], expected["group"]);
    }
}

/// Check every captured per-scenario repository option and seed fork.
#[test]
fn repository_options_match_captured_forks() {
    let root: Value = repository_options_fixture();
    let cases = root["cases"]
        .as_array()
        .expect("captured option cases are a list");
    assert_eq!(cases.len(), 24);
    for case in cases {
        let seed: u32 = u32::try_from(case["seed"].as_u64().expect("case seed is unsigned"))
            .expect("case seed fits u32");
        let name: &str = case["definition"]["name"]
            .as_str()
            .expect("case names its scenario");
        let git_version: &str = case["gitVersion"]
            .as_str()
            .expect("case names its Git version");
        let root_seed: u32 = derive_seed(seed, format!("{name}@{git_version}"));
        assert_eq!(
            u64::from(root_seed),
            case["scenarioSeed"]
                .as_u64()
                .expect("case records root seed")
        );
        let scenario_random: SeededRandom = SeededRandom::new(root_seed);
        let mut repository_random: SeededRandom = scenario_random.fork("repository");
        let workload_random: SeededRandom = scenario_random.fork("workload");
        assert_eq!(
            u64::from(repository_random.seed_u32()),
            case["repositorySeed"]
                .as_u64()
                .expect("case records repository seed")
        );
        assert_eq!(
            u64::from(workload_random.seed_u32()),
            case["workloadSeed"]
                .as_u64()
                .expect("case records workload seed")
        );
        let actual = repository_options(name, &mut repository_random)
            .expect("captured scenario name is known");
        let expected = parse_options(&case["options"]);
        assert_eq!(actual, expected, "{name} seed {seed} options");
        assert_eq!(
            repository_random.seed_u32(),
            scenario_random.fork("repository").seed_u32(),
            "{name} seed {seed} repository fork does not advance"
        );
        let expected_offset: Option<i64> = case["killOffset"].as_i64();
        let actual_offset: Option<i64> = if name == "sigkill-service-offset" {
            let mut kill_random: SeededRandom = workload_random.fork("kill");
            Some(
                plan_fault_offset(
                    &mut kill_random,
                    SERVICE_KILL_WINDOW_MIN_MS,
                    SERVICE_KILL_WINDOW_MAX_MS,
                )
                .expect("captured offset window is valid"),
            )
        } else {
            None
        };
        assert_eq!(
            actual_offset, expected_offset,
            "{name} seed {seed} kill offset"
        );
    }
}

/// Check unknown names and the lease-budget bound.
#[test]
fn unknown_names_and_lease_budget_are_checked() {
    let mut random: SeededRandom = SeededRandom::new(7);
    let error: String = repository_options("sigkill-service-unknown", &mut random)
        .expect_err("unknown names are refused");
    assert!(error.contains("unknown service-death scenario"));
    assert!(error.contains("sigkill-service-unknown"));
    assert!(claim_recovery_budget_fits(
        CLAIM_RECOVERY_BUDGET_MS,
        SCENARIO_TIMEOUT_MS
    ));
    assert!(!claim_recovery_budget_fits(
        CLAIM_LEASE_MS,
        SCENARIO_TIMEOUT_MS
    ));
    assert!(!claim_recovery_budget_fits(
        SCENARIO_TIMEOUT_MS,
        SCENARIO_TIMEOUT_MS
    ));
}
