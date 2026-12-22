//! What:
//! Replay of every captured foreign and hooked workload case.
//! Why:
//! The test checks expectations,
//! rejections,
//! workload digests,
//! ledger snapshots,
//! worktree bytes and invocations against the TypeScript oracle.

use super::fake_process::WorkloadFakeProcess;
use super::test_repository::repository_for;
use super::test_support::{
    OPTIONS_FIXTURE,
    WORKLOAD_FIXTURE,
    assert_case_state,
    assert_rejection,
    create_case_dirs,
    empty_trace,
    fixture_seed,
    fresh_root,
    scenario_sources,
    setup_variation,
};
use super::{
    repository_options,
    run,
};
use crate::commit_invariants_observation::ExpectationObservation;
use crate::concurrent_catalog_scenario_types::ScenarioContext;
use crate::concurrent_report_ledger::create_ledger;
use serde_json::Value;
use std::path::Path;

#[tokio::test]
async fn workload_cases_match_captured_expectations_ledger_files_and_invocations() {
    let options_root: Value =
        serde_json::from_str(OPTIONS_FIXTURE).expect("the repository options fixture is JSON");
    let max_jitter_ms: f64 = options_root["constants"]["MAX_JITTER_MS"]
        .as_f64()
        .expect("the fixture records MAX_JITTER_MS");
    let root: Value =
        serde_json::from_str(WORKLOAD_FIXTURE).expect("the workload fixture is JSON");
    for (index, case) in root["cases"]
        .as_array()
        .expect("workload cases are a list")
        .iter()
        .enumerate()
    {
        let scenario: &str = case["scenario"].as_str().expect("case scenario");
        let git_version: &str = case["gitVersion"].as_str().expect("case Git version");
        let variation: &str = case["variation"].as_str().expect("case variation");
        let seed: u32 = fixture_seed(case);
        let (_, mut repository_random, mut workload_random) =
            scenario_sources(scenario, git_version, seed);
        let options = repository_options(scenario, &mut repository_random)
            .unwrap_or_else(|error| panic!("{scenario} options: {error}"));
        let scratch = fresh_root(&format!("case-{index}-"));
        let root_path: &Path = scratch.path();
        create_case_dirs(root_path);
        setup_variation(root_path, variation);
        let head: String = case["ledger"]["attempts"]
            .as_array()
            .and_then(|attempts| return attempts.first())
            .and_then(|attempt| return attempt["headBefore"].as_str())
            .map(str::to_owned)
            .unwrap_or_default();
        let process = WorkloadFakeProcess::new(root_path, scenario, variation, head);
        let repository = repository_for(root_path, options);
        let mut ledger = create_ledger();
        let trace = empty_trace();
        let context = ScenarioContext {
            repository: &repository,
            ledger: &mut ledger,
            random: &mut workload_random,
            trace: &trace,
            git_version,
        };
        let result = run(scenario, context, &process, max_jitter_ms).await;
        let name: String = format!("{scenario} seed {seed} {variation}");
        if case["rejection"].is_null() {
            let expectations =
                result.unwrap_or_else(|error| panic!("{name} expected success, got {error}"));
            let expected: Vec<ExpectationObservation> =
                serde_json::from_value(case["expectations"].clone())
                    .expect("expected expectations parse");
            assert_eq!(expectations, expected, "{name} expectations");
        } else {
            let error = match result {
                Ok(_) => panic!("{name} expected a rejection"),
                Err(value) => value,
            };
            assert_rejection(&error, &case["rejection"], root_path, &name);
        }
        assert_case_state(&ledger, &process, root_path, case, &name);
    }
}
