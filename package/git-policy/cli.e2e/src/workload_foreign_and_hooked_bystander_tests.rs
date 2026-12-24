//! What:
//! Unknown-name and bystander-outcome controls for the foreign workload.
//! Why:
//! Unknown names must be refused without side effects,
//! and bystander failure details must match the captured engine-failure list.

use super::fake_process::{
    WorkloadFakeProcess,
    settled_outcome,
};
use super::foreign_run::bystander_problem;
use super::test_repository::repository_for;
use super::test_support::{
    create_case_dirs,
    empty_trace,
    fresh_root,
    scenario_sources,
};
use super::{
    repository_options,
    run,
};
use crate::concurrent_catalog_scenario_types::ScenarioContext;
use crate::concurrent_report_ledger::create_ledger;
use crate::concurrent_report_ledger_model::{
    AttemptMode,
    AttemptRecord,
};
use std::path::Path;

fn attempt_with(
    label: &str,
    exit_code: f64,
    stderr: &str,
) -> AttemptRecord {
    return AttemptRecord {
        label: label.to_owned(),
        token: format!("E2E-TOKEN-{label}"),
        mode: AttemptMode::Explicit,
        selected_paths: vec![String::from("w-0.txt")],
        captured: Vec::new(),
        started_at: 0.0,
        head_before: String::new(),
        expected_branch: String::from("main"),
        outcome: settled_outcome(exit_code, "", stderr),
        killed: false,
        requires_remote: true,
    };
}

#[tokio::test]
async fn unknown_workload_name_is_rejected_without_side_effects() {
    let scratch = fresh_root("unknown-name-");
    let root_path: &Path = scratch.path();
    create_case_dirs(root_path);
    let (_, mut repository_random, mut workload_random) =
        scenario_sources("ssh-signing-concurrent", "2.56.1", 0);
    let options = repository_options("ssh-signing-concurrent", &mut repository_random)
        .expect("known options build");
    let repository = repository_for(root_path, options);
    let process =
        WorkloadFakeProcess::new(root_path, "ssh-signing-concurrent", "normal", String::new());
    let mut ledger = create_ledger();
    let trace = empty_trace();
    let context = ScenarioContext {
        repository: &repository,
        ledger: &mut ledger,
        random: &mut workload_random,
        trace: &trace,
        git_version: "2.56.1",
    };
    let error = run("not-a-scenario", context, &process, 0.0)
        .await
        .expect_err("an unknown workload name is rejected");
    assert_eq!(error, "unknown foreign and hooked scenario: not-a-scenario");
    assert!(
        ledger.snapshot().attempts.is_empty(),
        "no attempt is recorded"
    );
    assert!(
        process.normalized_invocations().is_empty(),
        "no command starts"
    );
}

#[test]
fn bystander_problem_accepts_only_zero_or_the_named_unproven_owner_failure() {
    assert_eq!(bystander_problem(&attempt_with("w0", 0.0, "")), "");
    let accepted = "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"engine-failure\",\"code\":\"index-lock-unproven-owner\"}\n";
    assert_eq!(bystander_problem(&attempt_with("w1", 2.0, accepted)), "");
    let rejected = "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"engine-failure\",\"code\":\"other-failure\"}\n";
    assert_eq!(
        bystander_problem(&attempt_with("w2", 2.0, rejected)),
        "w2 exited 2 with engine failures [other-failure]"
    );
    let mixed = "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"engine-failure\",\"code\":\"other-failure\"}\n{\"schemaVersion\":1,\"sequence\":1,\"type\":\"engine-failure\",\"code\":\"index-lock-unproven-owner\"}\n";
    assert_eq!(
        bystander_problem(&attempt_with("w3", 2.0, mixed)),
        "w3 exited 2 with engine failures [other-failure, index-lock-unproven-owner]"
    );
    assert_eq!(
        bystander_problem(&attempt_with("w4", 1.0, "plain failure\n")),
        "w4 exited 1 with engine failures []"
    );
}
