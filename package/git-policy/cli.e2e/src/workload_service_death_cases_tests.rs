//! What:
//!  Sterile stand-in controls for the accepted service-death workloads.
//! Why:
//!  Every captured scenario and seed must reproduce TypeScript expectations,
//!  ledger records,
//!  workload digests,
//!  service calls and invocation arguments without a live service.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(await scenario.run(context)).toEqual(captured.ok)
//! ```

use crate::concurrent_catalog_scenario_types::ScenarioContext;
use crate::concurrent_report_ledger::{
    WorkloadLedger,
    workload_digest,
};
use crate::seeded_random::{
    SeededRandom,
    derive_seed,
};
use crate::workload_service_death_fake_world::{
    CaseSetup,
    FakeWorld,
    build_repository,
    empty_trace,
    fake_config,
};
use crate::workload_service_death_fixture::{
    assert_ledger_matches,
    captured_options_for,
    invocations_value,
    normalized_expectations,
    workload_cases_fixture,
};
use serde_json::Value;

/// Check every captured accepted workload case.
#[tokio::test(flavor = "multi_thread")]
async fn accepted_workload_cases_match_capture() {
    let root: Value = workload_cases_fixture();
    let cases = root["cases"].as_array().expect("workload cases are a list");
    assert_eq!(cases.len(), 24);
    for case in cases {
        let case_name: &str = case["case"].as_str().expect("case names itself");
        let scenario: &str = case["scenario"].as_str().expect("case names scenario");
        let seed: u32 = u32::try_from(case["seed"].as_u64().expect("case seed is unsigned"))
            .expect("case seed fits u32");
        let git_version: &str = case["gitVersion"].as_str().expect("case names Git version");
        let scenario_random: SeededRandom =
            SeededRandom::new(derive_seed(seed, format!("{scenario}@{git_version}")));
        let mut workload_random: SeededRandom = scenario_random.fork("workload");
        let options = captured_options_for(scenario, seed);
        let case_repo = build_repository(scenario, options, CaseSetup::Ordinary);
        let world = FakeWorld::new(fake_config(
            scenario,
            case_repo.repository.git_dir.clone(),
        ));
        let process = world.process();
        let service = world.service();
        let runner = world.runner();
        let launcher = world.launcher(&process);
        let mut ledger: WorkloadLedger = WorkloadLedger::default();
        let trace = empty_trace();
        let context = ScenarioContext {
            repository: &case_repo.repository,
            ledger: &mut ledger,
            random: &mut workload_random,
            trace: &trace,
            git_version,
        };
        let result = crate::workload_service_death_operations::run_with_operations(
            scenario,
            context,
            &process,
            &service,
            &launcher,
            &runner,
        )
        .await;
        let expectations = result.unwrap_or_else(|error| {
            panic!("{case_name} should succeed, got error: {error}");
        });
        let actual_expectations: Value = normalized_expectations(&expectations);
        assert_eq!(
            actual_expectations, case["outcome"]["ok"],
            "{case_name} expectations"
        );
        assert_ledger_matches(case_name, &ledger, &case["ledger"]);
        let digest: String = workload_digest(ledger.snapshot().attempts.as_slice());
        assert_eq!(
            digest,
            case["workloadDigest"].as_str().expect("case records workload digest"),
            "{case_name} workload digest"
        );
        assert_eq!(
            world.events_value(),
            case["serviceEvents"],
            "{case_name} service events"
        );
        assert_eq!(
            world.log(),
            case["serviceLog"].as_str().expect("case records service log"),
            "{case_name} service log"
        );
        assert_eq!(
            invocations_value(world.invocations().as_slice()),
            case["invocations"],
            "{case_name} wrapper invocations"
        );
    }
}

/// Check the captured live rows and current-service report files agree on digests and labels.
#[test]
fn live_report_rows_match_captured_digests() {
    let root: Value = workload_cases_fixture();
    let cases = root["cases"].as_array().expect("workload cases are a list");
    let live_reports = root["liveReports"]
        .as_array()
        .expect("captured live reports are a list");
    let scenarios = crate::workload_service_death::scenario_definitions();
    for seed in [0_u32, 1, 4294967295] {
        let report_text: &str = match seed {
            0 => include_str!("../fixtures/concurrent-commit-suite/current-service/seed-0.json"),
            1 => include_str!("../fixtures/concurrent-commit-suite/current-service/seed-1.json"),
            _ => include_str!(
                "../fixtures/concurrent-commit-suite/current-service/seed-4294967295.json"
            ),
        };
        let report: Value = serde_json::from_str(report_text).expect("live report is JSON");
        let rows = report["rows"].as_array().expect("live report rows are a list");
        let mut filtered: Vec<Value> = Vec::new();
        for row in rows {
            let name: &str = row["scenario"].as_str().expect("live row names scenario");
            if scenarios.iter().any(|definition| return definition.name == name) {
                filtered.push(row.clone());
            }
        }
        let captured_for_seed: &Value = live_reports
            .iter()
            .find(|entry| return entry["seed"].as_u64() == Some(u64::from(seed)))
            .expect("capture stores every seed report");
        assert_eq!(
            Value::Array(filtered),
            captured_for_seed["rows"],
            "seed {seed} live report rows match capture"
        );
        for case in cases {
            if case["seed"].as_u64() != Some(u64::from(seed)) {
                continue;
            }
            let scenario: &str = case["scenario"].as_str().expect("case names scenario");
            let row: &Value = captured_for_seed["rows"]
                .as_array()
                .expect("captured rows are a list")
                .iter()
                .find(|entry| return entry["scenario"].as_str() == Some(scenario))
                .expect("every scenario has a live row");
            assert_eq!(row["result"], "PASS", "{scenario} seed {seed} live result");
            let digest: &str = case["workloadDigest"]
                .as_str()
                .expect("case records workload digest");
            let reported: &str = row["workload"]
                .as_str()
                .expect("live row records workload digest prefix");
            assert!(
                digest.starts_with(reported),
                "{scenario} seed {seed}: captured digest {digest} does not start with {reported}"
            );
            let mut attempt_labels: Vec<String> = case["ledger"]["attempts"]
                .as_array()
                .expect("captured attempts are a list")
                .iter()
                .map(|attempt| {
                    return attempt["label"]
                        .as_str()
                        .expect("attempt names its label")
                        .to_owned();
                })
                .collect();
            attempt_labels.sort();
            let mut exit_labels: Vec<String> = row["exits"]
                .as_array()
                .expect("live row exits are a list")
                .iter()
                .map(|entry| {
                    let text: &str = entry.as_str().expect("exit entry is text");
                    return text
                        .split_once('=')
                        .expect("exit entry has =")
                        .0
                        .to_owned();
                })
                .collect();
            exit_labels.sort();
            assert_eq!(
                attempt_labels, exit_labels,
                "{scenario} seed {seed} attempt labels match live exits"
            );
        }
    }
}
