//! What:
//!  Captured workload replay controls for the amend and branch-switch scenarios.
//! Why:
//!  The committed TypeScript corpus pins expectations,
//!  rejections,
//!  ledger records and invocations for every captured case.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // replay workload_cases.json through the Rust run entry
//! ```

use crate::workload_amend_and_switch_support::assertions::assert_captured_case;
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
    AMEND_DURING_COMMITS_FILE_BYTES,
    BASELINE_AMEND_FILE_BYTES,
    CAPTURED_MAX_JITTER_MILLISECONDS,
    CONCURRENT_AMEND_PARTICIPANTS,
    STAGED_TEXT_BYTES,
    empty_trace,
    fake_oid,
};
use git_policy_cli_e2e::commit_shape_trace::CommitShapeTrace;
use git_policy_cli_e2e::concurrent_catalog_scenario_types::ScenarioContext;
use git_policy_cli_e2e::concurrent_report_ledger::create_ledger;
use git_policy_cli_e2e::seeded_random::SeededRandom;
use git_policy_cli_e2e::trace_replay_content::synthesize_text;
use git_policy_cli_e2e::workload_amend_and_switch;
use serde_json::Value;
use std::sync::Arc;

/// Replay every captured workload case through the Rust workload.
#[tokio::test(flavor = "multi_thread")]
async fn workload_cases_match_captured_cases() {
    // What: Load the captured workload document.
    // Why: Every success and rejection path compares against it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const document = workloadCasesFixture();
    // ```
    let document: Value = workload_cases_fixture();
    let git_version: String = document["gitVersion"]
        .as_str()
        .expect("the workload fixture names the Git version")
        .to_owned();
    let cases = document["cases"]
        .as_array()
        .expect("workload cases are a list");
    // What: Create the fixed fake object names once.
    // Why: Every case normalizes object names to `<oid>`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const baseOid = fakeOid('1');
    // ```
    let base_oid: String = fake_oid('1');
    let side_oid: String = fake_oid('2');
    let staged_oid: String = fake_oid('3');
    let landed_oid: String = fake_oid('4');
    let moved_parent_oid: String = fake_oid('5');
    let root_oid: String = fake_oid('0');
    for case in cases {
        // What: Read the scenario,
        // seed and mode of this captured case.
        // Why: Those fields select options and stand-in behavior.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const scenario = case.scenario; const seed = case.seed; const mode = case.mode;
        // ```
        let scenario: &str = case["scenario"]
            .as_str()
            .expect("a workload case names its scenario");
        let seed: f64 = case["seed"].as_f64().expect("a workload case names its seed");
        let mode: &str = case["mode"].as_str().expect("a workload case names its mode");
        let variant: &str = case
            .get("variant")
            .and_then(Value::as_str)
            .unwrap_or("");
        let case_name: String = format!("{scenario} seed {seed} {variant}");
        // What: Create one disposable scenario root.
        // Why: Cases must not share state or host paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = freshRoot();
        // ```
        let scratch = fresh_root();
        let root = scratch.path();
        // What: Derive the scenario source and build repository options.
        // Why: The workload must receive the same repository facts as TypeScript.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const random = scenarioRandom(scenario, seed, gitVersion);
        // const options = repository_options(scenario, random.fork('repository'));
        // ```
        let random: SeededRandom = scenario_random(scenario, seed, git_version.as_str());
        let mut repository_random: SeededRandom = random.fork("repository");
        let options = workload_amend_and_switch::repository_options(
            scenario,
            &mut repository_random,
        )
        .expect("the case repository options build");
        let repository = build_repository(root, options);
        // What: Build the ledger,
        // workload source and context structures.
        // Why: These are the exact fields the lifecycle supplies.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ledger = createLedger();
        // const workloadRandom = random.fork('workload');
        // ```
        let mut ledger = create_ledger();
        let mut workload_random: SeededRandom = random.fork("workload");
        let trace: CommitShapeTrace = empty_trace();
        // What: Compute the staged blob bytes for the lint-staged case.
        // Why: Index capture reads those exact bytes from Git.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stagedBytes = synthesizeText({ random: workloadRandom.fork('partial.txt:staged'), size: 600 });
        // ```
        let staged_bytes: Vec<u8> = if scenario == "baseline-lint-staged" {
            let mut staged_random: SeededRandom = workload_random.fork("partial.txt:staged");
            synthesize_text(&mut staged_random, STAGED_TEXT_BYTES)
                .expect("the staged blob bytes synthesize")
        } else {
            Vec::new()
        };
        // What: Compute captured amend bytes for the amend landing check.
        // Why: The scripted tree read must return the bytes the attempt captured.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const amendBytes = synthesizeText({ random: workloadRandom.fork('amend'), size });
        // ```
        let captured_bytes: Vec<u8> = if scenario == "baseline-amend" {
            let mut amend_random: SeededRandom = workload_random.fork("amend");
            synthesize_text(&mut amend_random, BASELINE_AMEND_FILE_BYTES)
                .expect("the baseline amend bytes synthesize")
        } else if scenario == "amend-during-commits" {
            let mut amend_random: SeededRandom = workload_random.fork("amend");
            synthesize_text(&mut amend_random, AMEND_DURING_COMMITS_FILE_BYTES)
                .expect("the concurrent amend bytes synthesize")
        } else {
            Vec::new()
        };
        // What: Build the shared invocation recorder.
        // Why: The process and reader both append to one comparable log.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const recorder = new InvocationRecorder();
        // ```
        let recorder = Arc::new(InvocationRecorder::new());
        // What: Select a barrier for the four-party concurrent case.
        // Why: Three bystanders and the amend all start together.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const barrier = mode.startsWith('barrier') ? new Barrier(4) : null;
        // ```
        let barrier: Option<Arc<tokio::sync::Barrier>> = if mode.starts_with("barrier") {
            Some(Arc::new(tokio::sync::Barrier::new(
                CONCURRENT_AMEND_PARTICIPANTS,
            )))
        } else {
            None
        };
        // What: Assemble the process stand-in controls from this case.
        // Why: Captured failure words and modes drive scripted outcomes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const config = { mode, failOn: case.failOn, wrapperFailOn: case.wrapperFailOn, ... };
        // ```
        let config = ReplayConfig {
            base_oid: base_oid.clone(),
            side_oid: side_oid.clone(),
            staged_oid: staged_oid.clone(),
            staged_bytes,
            fail_on: case
                .get("failOn")
                .and_then(Value::as_str)
                .map(str::to_owned),
            wrapper_fail_on: case
                .get("wrapperFailOn")
                .and_then(Value::as_str)
                .map(str::to_owned),
            branch_held: mode == "branch-held",
            barrier,
        };
        let process = ReplayProcess::new(Arc::clone(&recorder), config);
        // What: Build the scripted amend evidence reader.
        // Why: Moved and unmoved landing cases share one expectation path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reads = new FixtureAmendReads(...);
        // ```
        let reads = FixtureAmendReads::new(
            Arc::clone(&recorder),
            repository.real_git.clone(),
            repository.worktree.clone(),
            repository.real_env.clone(),
            AmendReadsConfig {
                base_oid: base_oid.clone(),
                root_oid: root_oid.clone(),
                moved_parent_oid: moved_parent_oid.clone(),
                landed_oid: landed_oid.clone(),
                moved: mode == "barrier-moved",
                selected_path: String::from("amend.txt"),
                captured_bytes,
            },
        );
        // What: Build the scenario context borrowing ledger and seeded source.
        // Why: The public run entry consumes that exact context shape.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const context = { repository, ledger, random: workloadRandom, trace, gitVersion };
        // ```
        let context = ScenarioContext {
            repository: &repository,
            ledger: &mut ledger,
            random: &mut workload_random,
            trace: &trace,
            git_version: git_version.as_str(),
        };
        // What: Run the actual workload through the public entry.
        // Why: This covers every step and failure branch the fixture captured.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const actual = await run(scenario, context, process, reads, maxJitterMs);
        // ```
        let actual = workload_amend_and_switch::run(
            scenario,
            context,
            &process,
            &reads,
            CAPTURED_MAX_JITTER_MILLISECONDS,
        )
        .await;
        // What: Compare expectations,
        // ledger and normalized invocations with the fixture.
        // Why: Every field and byte is part of the durable oracle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // assertCapturedCase(caseName, case, actual, ledger, repository, recorder, root);
        // ```
        assert_captured_case(
            case_name.as_str(),
            case,
            &actual,
            &ledger,
            &repository,
            &recorder,
            root,
        );
    }
}
