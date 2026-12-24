//! What:
//! Captured-reference controls for repository options and current-service reports.
//! Why:
//! The TypeScript corpus and live reports pin the option construction and workload digests.

use super::option_check::compare_options;
use super::test_support::{
    OPTIONS_FIXTURE,
    WORKLOAD_FIXTURE,
    fixture_seed,
    scenario_sources,
};
use super::{
    HOOKED_WORKERS,
    repository_options,
};
use crate::concurrent_repository_model::RepositoryOptions;
use crate::seeded_random::SeededRandom;
use serde_json::Value;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

const CURRENT_SERVICE_DIRECTORY: &str = "fixtures/concurrent-commit-suite/current-service";
const REPORT_DIGEST_PREFIX_BYTES: usize = 12;

#[test]
fn repository_options_match_captured_cases_and_reject_unknown_names() {
    let root: Value =
        serde_json::from_str(OPTIONS_FIXTURE).expect("the repository options fixture is JSON");
    assert_eq!(
        root["constants"]["HOOKED_WORKERS"].as_f64(),
        Some(HOOKED_WORKERS),
        "hook worker count"
    );
    for case in root["cases"].as_array().expect("option cases are a list") {
        let scenario: &str = case["scenario"].as_str().expect("case scenario");
        let git_version: &str = case["gitVersion"].as_str().expect("case Git version");
        let seed: u32 = fixture_seed(case);
        let (root_random, mut repository_random, workload_random) =
            scenario_sources(scenario, git_version, seed);
        assert_eq!(
            u64::from(root_random.seed_u32()),
            case["scenarioSeed"].as_u64().expect("scenarioSeed"),
            "{scenario} {seed} scenario seed"
        );
        assert_eq!(
            u64::from(repository_random.seed_u32()),
            case["repositorySeed"].as_u64().expect("repositorySeed"),
            "{scenario} {seed} repository seed"
        );
        assert_eq!(
            u64::from(workload_random.seed_u32()),
            case["workloadSeed"].as_u64().expect("workloadSeed"),
            "{scenario} {seed} workload seed"
        );
        let actual: RepositoryOptions = repository_options(scenario, &mut repository_random)
            .unwrap_or_else(|error| panic!("{scenario} {seed}: {error}"));
        compare_options(&actual, &case["options"], &format!("{scenario} {seed}"));
    }
    for unknown in [
        "",
        "not-a-scenario",
        "hooks-config-concurrent@2.56.1",
        "FOREIGN-INDEX-LOCK-UNPROVEN",
    ] {
        let mut random = SeededRandom::new(0);
        let error = repository_options(unknown, &mut random)
            .expect_err(&format!("unknown scenario {unknown:?} is rejected"));
        assert_eq!(
            error,
            format!("unknown foreign and hooked scenario: {unknown}"),
            "unknown option scenario message"
        );
    }
}

#[test]
fn captured_workload_cases_match_current_service_report_rows() {
    let root: Value = serde_json::from_str(WORKLOAD_FIXTURE).expect("the workload fixture is JSON");
    let report_directory = Path::new(env!("CARGO_MANIFEST_DIR")).join(CURRENT_SERVICE_DIRECTORY);
    for case in root["cases"].as_array().expect("workload cases are a list") {
        if case["variation"].as_str() != Some("normal") {
            continue;
        }
        let scenario: &str = case["scenario"].as_str().expect("case scenario");
        let seed: u32 = fixture_seed(case);
        let name: String = format!("{scenario} seed {seed}");
        let report_path: PathBuf = report_directory.join(format!("seed-{seed}.json"));
        let report: Value = serde_json::from_str(
            fs::read_to_string(report_path.as_path())
                .unwrap_or_else(|error| panic!("read {}: {error}", report_path.display()))
                .as_str(),
        )
        .expect("the current-service report is JSON");
        let row = report["rows"]
            .as_array()
            .expect("report rows are a list")
            .iter()
            .find(|row| return row["scenario"].as_str() == Some(scenario))
            .unwrap_or_else(|| panic!("{name} has a report row"));
        assert_eq!(row["result"].as_str(), Some("PASS"), "{name} report result");
        assert_eq!(
            row["git"].as_str(),
            case["gitVersion"].as_str(),
            "{name} report Git version"
        );
        assert_eq!(
            row["violations"]
                .as_array()
                .expect("report violations")
                .len(),
            0,
            "{name} has no violations"
        );
        let digest: &str = case["workloadDigest"]
            .as_str()
            .expect("case workload digest");
        assert_eq!(
            row["workload"].as_str(),
            digest.get(..REPORT_DIGEST_PREFIX_BYTES),
            "{name} workload prefix"
        );
        let mut expected_exits: Vec<String> =
            serde_json::from_value(row["exits"].clone()).expect("report exits are strings");
        let mut actual_exits: Vec<String> = case["ledger"]["attempts"]
            .as_array()
            .expect("case attempts are a list")
            .iter()
            .map(|attempt| {
                return format!(
                    "{}={}",
                    attempt["label"].as_str().expect("attempt label"),
                    attempt["outcome"]["exitCode"]
                        .as_i64()
                        .expect("attempt exit")
                );
            })
            .collect();
        expected_exits.sort();
        actual_exits.sort();
        assert_eq!(actual_exits, expected_exits, "{name} exits");
    }
}
