//! What:
//!  Rejected service-death workload controls and extra typed-boundary refusals.
//! Why:
//!  The port must propagate service,
//!  process,
//!  branch-read and queue refusals instead of returning recorded success.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await expect(run()).rejects.toThrow(captured.error.message)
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
    FakeConfig,
    FakeWorld,
    build_repository,
    empty_trace,
    fake_config,
};
use crate::workload_service_death_fixture::{
    assert_ledger_matches,
    captured_options_for,
    invocations_value,
    normalized_root_text,
    workload_cases_fixture,
};
use serde_json::Value;

/// Check every captured rejected workload case.
#[tokio::test(flavor = "multi_thread")]
async fn rejected_workload_cases_match_capture() {
    let root: Value = workload_cases_fixture();
    let cases = root["rejectionCases"]
        .as_array()
        .expect("rejection cases are a list");
    assert_eq!(cases.len(), 4);
    for case in cases {
        let case_name: &str = case["case"].as_str().expect("case names itself");
        let scenario: &str = case["scenario"].as_str().expect("case names scenario");
        let seed: u32 = u32::try_from(case["seed"].as_u64().expect("case seed is unsigned"))
            .expect("case seed fits u32");
        let git_version: &str = case["gitVersion"].as_str().expect("case names Git version");
        let mut config: FakeConfig = fake_config(scenario, std::path::PathBuf::new());
        let mut setup: CaseSetup = CaseSetup::Ordinary;
        if case_name.ends_with("restart-refused") {
            config.restart_refused = true;
        } else if case_name.ends_with("head-read-refused") {
            config.head_read_refused = true;
        } else if case_name.ends_with("missing-wrapper-start") {
            config.missing_wrapper_start = true;
        } else if case_name.ends_with("missing-branch-ref") {
            setup = CaseSetup::MissingBranchReference;
        } else {
            panic!("unknown rejection case {case_name}");
        }
        let options = captured_options_for(scenario, seed);
        let case_repo = build_repository(scenario, options, setup);
        config.git_dir = case_repo.repository.git_dir.clone();
        let world = FakeWorld::new(config);
        let process = world.process();
        let service = world.service();
        let runner = world.runner();
        let launcher = world.launcher(&process);
        let scenario_random: SeededRandom =
            SeededRandom::new(derive_seed(seed, format!("{scenario}@{git_version}")));
        let mut workload_random: SeededRandom = scenario_random.fork("workload");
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
        let error: String = match result {
            Ok(_) => panic!("{case_name} should reject"),
            Err(message) => message,
        };
        if case_name.ends_with("missing-branch-ref") {
            assert!(
                error.contains("No such file or directory"),
                "{case_name}: unexpected branch rejection {error}"
            );
        } else {
            let actual_message: String = normalized_root_text(error.as_str(), case_repo.root.as_path());
            assert_eq!(
                actual_message,
                case["outcome"]["error"]["message"]
                    .as_str()
                    .expect("rejection records a message"),
                "{case_name} rejection message"
            );
        }
        assert_ledger_matches(case_name, &ledger, &case["ledger"]);
        let digest: String = workload_digest(ledger.snapshot().attempts.as_slice());
        assert_eq!(
            digest,
            case["workloadDigest"]
                .as_str()
                .expect("rejection records workload digest"),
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
        if !case_name.ends_with("missing-branch-ref") {
            assert_eq!(
                invocations_value(world.invocations().as_slice()),
                case["invocations"],
                "{case_name} wrapper invocations"
            );
        }
    }
}

/// Build one offset control with the fixed seed zero options.
fn offset_control(config_patch: impl FnOnce(&mut FakeConfig)) -> (FakeConfig, crate::workload_service_death_fake_world::CaseRepository) {
    let options = captured_options_for("sigkill-service-offset", 0);
    let case_repo = build_repository("sigkill-service-offset", options, CaseSetup::Ordinary);
    let mut config: FakeConfig = fake_config(
        "sigkill-service-offset",
        case_repo.repository.git_dir.clone(),
    );
    config_patch(&mut config);
    return (config, case_repo);
}

/// Check that an unknown workload name is refused before any workload action.
#[tokio::test(flavor = "multi_thread")]
async fn unknown_workload_name_is_rejected_without_actions() {
    let (config, case_repo) = offset_control(|_config| {});
    let world = FakeWorld::new(config);
    let process = world.process();
    let service = world.service();
    let runner = world.runner();
    let launcher = world.launcher(&process);
    let mut ledger: WorkloadLedger = WorkloadLedger::default();
    let mut random: SeededRandom = SeededRandom::new(3);
    let trace = empty_trace();
    let context = ScenarioContext {
        repository: &case_repo.repository,
        ledger: &mut ledger,
        random: &mut random,
        trace: &trace,
        git_version: "2.56.1",
    };
    let result = crate::workload_service_death_operations::run_with_operations(
        "sigkill-unknown",
        context,
        &process,
        &service,
        &launcher,
        &runner,
    )
    .await;
    let error: String = match result {
        Ok(_) => panic!("unknown workload name must reject"),
        Err(message) => message,
    };
    assert!(error.contains("unknown service-death scenario"));
    assert!(error.contains("sigkill-unknown"));
    assert_eq!(world.events_value(), Value::Array(Vec::new()));
    assert!(ledger.snapshot().attempts.is_empty());
    assert!(world.invocations().is_empty());
}

/// Check that queue start and wait refusals reach the caller.
#[tokio::test(flavor = "multi_thread")]
async fn queue_refusals_are_propagated() {
    let (start_config, start_repo) = offset_control(|config| {
        config.queue_start_error = Some(String::from("queue start refused by stand-in"));
    });
    let start_world = FakeWorld::new(start_config);
    let start_process = start_world.process();
    let start_service = start_world.service();
    let start_runner = start_world.runner();
    let start_launcher = start_world.launcher(&start_process);
    let start_random_seed: u32 = derive_seed(0, "sigkill-service-offset@2.56.1");
    let mut start_workload_random: SeededRandom =
        SeededRandom::new(start_random_seed).fork("workload");
    let mut start_ledger: WorkloadLedger = WorkloadLedger::default();
    let start_trace = empty_trace();
    let start_result = crate::workload_service_death_operations::run_with_operations(
        "sigkill-service-offset",
        ScenarioContext {
            repository: &start_repo.repository,
            ledger: &mut start_ledger,
            random: &mut start_workload_random,
            trace: &start_trace,
            git_version: "2.56.1",
        },
        &start_process,
        &start_service,
        &start_launcher,
        &start_runner,
    )
    .await;
    assert_eq!(
        match start_result {
            Ok(_) => panic!("queue start refusal must reject"),
            Err(message) => message,
        },
        "queue start refused by stand-in"
    );
    assert_eq!(start_ledger.snapshot().worktree.len(), 6);
    assert_eq!(
        start_world.events_value(),
        serde_json::from_str::<Value>("[{\"call\":\"stall\"}]").expect("stall event JSON")
    );
    let (wait_config, wait_repo) = offset_control(|config| {
        config.queue_wait_error = Some(String::from("queue wait refused by stand-in"));
    });
    let wait_world = FakeWorld::new(wait_config);
    let wait_process = wait_world.process();
    let wait_service = wait_world.service();
    let wait_runner = wait_world.runner();
    let wait_launcher = wait_world.launcher(&wait_process);
    let mut wait_workload_random: SeededRandom =
        SeededRandom::new(start_random_seed).fork("workload");
    let mut wait_ledger: WorkloadLedger = WorkloadLedger::default();
    let wait_trace = empty_trace();
    let wait_result = crate::workload_service_death_operations::run_with_operations(
        "sigkill-service-offset",
        ScenarioContext {
            repository: &wait_repo.repository,
            ledger: &mut wait_ledger,
            random: &mut wait_workload_random,
            trace: &wait_trace,
            git_version: "2.56.1",
        },
        &wait_process,
        &wait_service,
        &wait_launcher,
        &wait_runner,
    )
    .await;
    assert_eq!(
        match wait_result {
            Ok(_) => panic!("queue wait refusal must reject"),
            Err(message) => message,
        },
        "queue wait refused by stand-in"
    );
    assert_eq!(wait_world.invocations().len(), 1);
    assert_eq!(wait_ledger.snapshot().worktree.len(), 6);
}
