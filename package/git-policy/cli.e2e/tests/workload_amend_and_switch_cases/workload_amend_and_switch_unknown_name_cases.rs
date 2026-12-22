//! What:
//!  Unknown scenario name rejection control for the public run entry.
//! Why:
//!  The dispatch must reject unknown names before any workload step or process starts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // assert run rejects an unknown scenario name without side effects
//! ```

use crate::workload_amend_and_switch_support::config::ReplayConfig;
use crate::workload_amend_and_switch_support::fixture::{
    scenario_random,
    workload_cases_fixture,
};
use crate::workload_amend_and_switch_support::process::ReplayProcess;
use crate::workload_amend_and_switch_support::reader::{
    AmendReadsConfig,
    FixtureAmendReads,
};
use crate::workload_amend_and_switch_support::recorder::InvocationRecorder;
use crate::workload_amend_and_switch_support::repository::{
    build_repository,
    fresh_root,
};
use crate::workload_amend_and_switch_support::scenario_inputs::{
    CAPTURED_MAX_JITTER_MILLISECONDS,
    empty_trace,
    fake_oid,
};
use git_policy_cli_e2e::commit_shape_trace::CommitShapeTrace;
use git_policy_cli_e2e::concurrent_catalog_scenario_types::ScenarioContext;
use git_policy_cli_e2e::concurrent_report_ledger::create_ledger;
use git_policy_cli_e2e::seeded_random::SeededRandom;
use git_policy_cli_e2e::workload_amend_and_switch;
use serde_json::Value;
use std::sync::Arc;

/// Check the public run entry rejects an unknown scenario without touching the repository.
#[tokio::test(flavor = "multi_thread")]
async fn run_rejects_unknown_scenario_names() {
    // What: Read the captured Git version and build a normal repository.
    // Why: The unknown-name check must fail before any workload step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gitVersion = workloadCasesFixture().gitVersion;
    // ```
    let document: Value = workload_cases_fixture();
    let git_version: String = document["gitVersion"]
        .as_str()
        .expect("the workload fixture names the Git version")
        .to_owned();
    let scratch = fresh_root();
    let root = scratch.path();
    let random: SeededRandom = scenario_random("baseline-amend", 0.0, git_version.as_str());
    let mut repository_random: SeededRandom = random.fork("repository");
    let options = workload_amend_and_switch::repository_options(
        "baseline-amend",
        &mut repository_random,
    )
    .expect("the control repository options build");
    let repository = build_repository(root, options);
    // What: Build inert process and reader stand-ins.
    // Why: The rejected run must not start or read anything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recorder = new InvocationRecorder();
    // ```
    let recorder = Arc::new(InvocationRecorder::new());
    let process = ReplayProcess::new(
        Arc::clone(&recorder),
        ReplayConfig {
            base_oid: fake_oid('1'),
            side_oid: fake_oid('2'),
            staged_oid: fake_oid('3'),
            staged_bytes: Vec::new(),
            fail_on: None,
            wrapper_fail_on: None,
            branch_held: false,
            barrier: None,
        },
    );
    let reads = FixtureAmendReads::new(
        Arc::clone(&recorder),
        repository.real_git.clone(),
        repository.worktree.clone(),
        repository.real_env.clone(),
        AmendReadsConfig {
            base_oid: fake_oid('1'),
            root_oid: fake_oid('0'),
            moved_parent_oid: fake_oid('5'),
            landed_oid: fake_oid('4'),
            moved: false,
            selected_path: String::from("amend.txt"),
            captured_bytes: Vec::new(),
        },
    );
    // What: Build the mutable ledger and scenario context.
    // Why: The public entry requires the complete context record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ledger = createLedger();
    // ```
    let mut ledger = create_ledger();
    let mut workload_random: SeededRandom = random.fork("workload");
    let trace: CommitShapeTrace = empty_trace();
    let context = ScenarioContext {
        repository: &repository,
        ledger: &mut ledger,
        random: &mut workload_random,
        trace: &trace,
        git_version: git_version.as_str(),
    };
    // What: Call the public entry with an unknown scenario name.
    // Why: It must reject and leave ledger and invocation log empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = await run('unlisted-amend-scenario', context, process, reads, 40);
    // ```
    let result = workload_amend_and_switch::run(
        "unlisted-amend-scenario",
        context,
        &process,
        &reads,
        CAPTURED_MAX_JITTER_MILLISECONDS,
    )
    .await;
    let error: String =
        result.expect_err("an unknown scenario name is rejected by run");
    assert!(
        error.contains("unlisted-amend-scenario"),
        "unknown run error {error:?} names the scenario"
    );
    assert!(
        ledger.snapshot().attempts.is_empty(),
        "an unknown run records no attempts"
    );
    assert!(
        recorder.specifications().is_empty(),
        "an unknown run starts no command"
    );
}
