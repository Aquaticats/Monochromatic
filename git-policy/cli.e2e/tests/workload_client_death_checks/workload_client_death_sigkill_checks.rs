//! What:
//!  Workload controls for the five SIGKILL scenarios.
//! Why:
//!  Each kill point must kill or settle the victim,
//!  settle the bystander and follow-up,
//!  and match its captured live report exits.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // controls for SIGKILL_SCENARIOS
//! ```

/// Import the shared assertion helpers.
/// What:
///     The support module builds the trace and workload random and compares live exits.
/// Why:
///     Kill point controls share these deterministic inputs and report assertions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assertMatchesLiveReports(scenario, attempts);
/// ```
use crate::workload_client_death_test_support::workload_client_death_check_support::{
    assert_all_hold,
    assert_matches_live_reports,
    empty_trace,
    expectation_names,
    snapshot_attempts,
    workload_random,
};
/// Import the recording stand-ins.
/// What:
///     `FakeProcess`,
/// `TestLauncher`,
/// `TestService` and `TestScenarioRoot` form the sterile fixture.
/// Why:
///     The workload runs real helpers without a wrapper or live service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const process = new FakeProcess(behavior);
/// ```
use crate::workload_client_death_test_support::workload_client_death_test_launcher::{
    TestLauncher,
    TestService,
};
use crate::workload_client_death_test_support::workload_client_death_test_process::{
    FakeBehavior,
    FakeProcess,
};
use crate::workload_client_death_test_support::workload_client_death_test_repository::{
    TestScenarioRoot,
    branch_reference_path,
    marker_file,
};
/// Import scenario queue,
/// context and ledger types.
/// What:
///     `QueueConnection`,
/// `ScenarioContext` and `create_ledger` build the workload context.
/// Why:
///     The public entry receives these typed values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ledger = createLedger();
/// ```
use git_policy_cli_e2e::concurrent_catalog_scenario_queue::QueueConnection;
use git_policy_cli_e2e::concurrent_catalog_scenario_types::ScenarioContext;
use git_policy_cli_e2e::concurrent_report_ledger::create_ledger;
/// Import the public workload entry and kill points.
/// What:
///     `run` dispatches a scenario and `KillPoint` names the five SIGKILL points.
/// Why:
///     Controls exercise the same entry the runtime will call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await definition.run(context);
/// ```
use git_policy_cli_e2e::workload_client_death::{
    KillPoint,
    run,
};
/// Import filesystem writes for editor markers.
/// What:
///     `fs::write` creates the marker file the real editor program would create.
/// Why:
///     The barrier wait then returns marker immediately.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFile(marker, '');
/// ```
use std::fs;

/// What:
///  Run the five SIGKILL workloads and compare their exits with the live reports.
/// Why:
///  Every point must preserve attempt labels,
///  kill flags,
///  service resume calls and expectation order.
#[tokio::test(flavor = "multi_thread")]
async fn sigkill_workloads_match_live_report_exits() {
    let counts: [KillPoint; 5] = [
        KillPoint::EditorOpen,
        KillPoint::EditorWritten,
        KillPoint::Queued,
        KillPoint::AfterLanding,
        KillPoint::Offset,
    ];
    for point in counts {
        let root = TestScenarioRoot::start("wd-sig-").await;
        let scenario_name = point.scenario_name();
        if point == KillPoint::EditorOpen || point == KillPoint::EditorWritten {
            let marker = marker_file(&root.repository, "E2E-TOKEN-victim", point.as_str());
            fs::write(marker.as_path(), "").expect("the editor marker is written");
        }
        let branch_path = branch_reference_path(&root.repository);
        let branch_move = if point == KillPoint::AfterLanding {
            Some((branch_path.clone(), String::from("head-after\n")))
        } else {
            None
        };
        let log_stdout = if point == KillPoint::AfterLanding {
            String::from("commit-victim\n")
        } else {
            String::new()
        };
        let process = FakeProcess::new(FakeBehavior {
            log_stdout,
            head_output: String::from("head-before\n"),
            hold_victim: point != KillPoint::Offset,
            branch_move,
            ..FakeBehavior::default()
        });
        let service = TestService::new(None, None);
        let launcher = TestLauncher {
            process: &process,
            connection: QueueConnection::Connected,
        };
        let mut ledger = create_ledger();
        let mut random = workload_random(scenario_name.as_str(), 0);
        let trace = empty_trace();
        let context = ScenarioContext {
            repository: &root.repository,
            ledger: &mut ledger,
            random: &mut random,
            trace: &trace,
            git_version: "2.56.1",
        };
        let expectations = run(
            scenario_name.as_str(),
            context,
            &process,
            &service,
            &launcher,
            40.0,
        )
        .await
        .expect("the SIGKILL workload runs");
        assert_all_hold(expectations.as_slice());
        let names = expectation_names(expectations.as_slice());
        assert_eq!(
            names[0],
            if point == KillPoint::Queued {
                "agents-queued-in-order"
            } else if point == KillPoint::Offset {
                "bystander-succeeds"
            } else {
                "victim-reached-point"
            }
        );
        if point == KillPoint::Offset {
            assert_eq!(names.len(), 3);
            assert!(!names.contains(&String::from("victim-was-killed")));
        } else {
            assert!(names.contains(&String::from("victim-was-killed")));
        }
        let attempts = snapshot_attempts(&ledger);
        assert_eq!(attempts.len(), 3, "{scenario_name} attempts");
        assert_matches_live_reports(scenario_name.as_str(), attempts.as_slice());
        let events = service.events();
        if point == KillPoint::Queued || point == KillPoint::AfterLanding {
            assert_eq!(events, vec![String::from("stall"), String::from("resume")]);
        } else {
            assert!(
                events.is_empty(),
                "{scenario_name} service events {events:?}"
            );
        }
        let expected_kills = if point == KillPoint::Offset { 0 } else { 1 };
        assert_eq!(
            process.kill_calls(),
            expected_kills,
            "{scenario_name} kill calls"
        );
        assert!(root.repository.worktree.join("victim.txt").exists());
        assert!(root.repository.worktree.join("bystander.txt").exists());
        assert!(root.repository.worktree.join("follow-up.txt").exists());
        root.dispose().await;
    }
}
