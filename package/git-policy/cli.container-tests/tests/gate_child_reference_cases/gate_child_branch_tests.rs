//! What:
//!  Focused branch tests for constants,
//!  cleanup deadline,
//!  capture-off runs and sampled process ordering.
//! Why:
//!  The captured corpus covers the shared cases;
//!  these controls cover the cleanup bound and injected process observations
//!  whose exact values vary on a live host.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(await removeContainerWithDeadline(...)).rejects.toThrow('still running after 200 ms');
//! ```

use super::gate_child_fixture_support::helper_program;
use super::gate_child_fixture_support::read_fixture;
use super::gate_child_fixture_support::scratch_dir;
use git_policy_cli_container_tests::gate_child_bounded_process::GateChildBoundedRequest;
use git_policy_cli_container_tests::gate_child_bounded_process::run_bounded_program;
use git_policy_cli_container_tests::gate_child_container::CONTAINER_REMOVAL_DEADLINE_MILLISECONDS;
use git_policy_cli_container_tests::gate_child_container::remove_gate_container_with_deadline;
use git_policy_cli_container_tests::gate_child_container_id_file::CONTAINER_ID_DEADLINE_MILLISECONDS;
use git_policy_cli_container_tests::gate_child_container_processes::GATE_PROCESS_POLL_MILLISECONDS;
use git_policy_cli_container_tests::gate_child_container_processes::GateChildProcessRead;
use git_policy_cli_container_tests::gate_child_container_processes::container_processes_with;
use git_policy_cli_container_tests::gate_child_container_processes::status_field;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

/// Install the native helper under one podman link.
fn install_podman(bin_dir: &Path) {
    fs::create_dir_all(bin_dir).expect("podman bin exists");
    let link: PathBuf = bin_dir.join("podman");
    std::os::unix::fs::symlink(helper_program(), link.as_path())
        .expect("podman helper link is made");
}

/// The environment for one direct removal run.
fn podman_environment(
    root: &Path,
    bin_dir: &Path,
) -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    let existing: String = std::env::var("PATH").unwrap_or_default();
    environment.insert(
        String::from("PATH"),
        format!("{}:{existing}", bin_dir.display()),
    );
    environment.insert(
        String::from("HOME"),
        root.to_string_lossy().into_owned(),
    );
    environment.insert(String::from("GATE_CHILD_PODMAN"), String::from("1"));
    environment.insert(String::from("GATE_RM_HANG"), String::from("1"));
    return environment;
}

#[test]
fn constants_match_the_captured_fixture() {
    let fixture: Value = read_fixture("constants.json");
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("constant cases");
    for case in cases {
        let name: &str = case["name"].as_str().expect("constant name");
        let expected: u64 = case["value"].as_u64().expect("constant value");
        let actual: u64 = match name {
            "containerRemovalDeadlineMilliseconds" => CONTAINER_REMOVAL_DEADLINE_MILLISECONDS,
            "containerIdDeadlineMilliseconds" => CONTAINER_ID_DEADLINE_MILLISECONDS,
            "gateProcessPollMilliseconds" => GATE_PROCESS_POLL_MILLISECONDS,
            other => panic!("unknown constant {other}"),
        };
        assert_eq!(actual, expected, "constant {name}");
    }
}

#[tokio::test]
async fn removal_obeys_its_own_deadline_and_reports_the_refusal() {
    let tree = scratch_dir("removal-deadline-");
    let bin_dir: PathBuf = tree.path().join("bin");
    install_podman(bin_dir.as_path());
    let environment: BTreeMap<String, String> =
        podman_environment(tree.path(), bin_dir.as_path());
    let answer = remove_gate_container_with_deadline(
        tree.path().join("suite.cid").to_string_lossy().as_ref(),
        Some(&environment),
        200,
    )
    .await;
    let error = answer.expect_err("a removal that hangs is refused");
    assert_eq!(error.name(), "CommandStoppedAtItsDeadlineError");
    assert_eq!(
        error.message(),
        "podman rm was still running after 200 ms, the bound it is given, so it and everything it started were stopped."
    );
}

#[tokio::test]
async fn removal_allows_a_nonzero_exit_as_its_allow_failure_contract_states() {
    let tree = scratch_dir("removal-nonzero-");
    let bin_dir: PathBuf = tree.path().join("bin");
    install_podman(bin_dir.as_path());
    let mut environment: BTreeMap<String, String> =
        podman_environment(tree.path(), bin_dir.as_path());
    environment.remove("GATE_RM_HANG");
    environment.insert(String::from("GATE_RM_EXIT"), String::from("5"));
    let answer = remove_gate_container_with_deadline(
        tree.path().join("suite.cid").to_string_lossy().as_ref(),
        Some(&environment),
        5_000,
    )
    .await;
    assert!(answer.is_ok(), "nonzero removal status is allowed");
}

#[tokio::test]
async fn capture_off_returns_empty_output_fields() {
    let tree = scratch_dir("capture-off-");
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert(String::from("GATE_CHILD_SCENARIO"), String::from("unused"));
    let request = GateChildBoundedRequest {
        program: helper_program().to_string_lossy().into_owned(),
        args: Vec::new(),
        environment: Some(environment),
        working_directory: None,
        capture: false,
        capture_limit_bytes: 16,
        deadline_milliseconds: 5_000,
    };
    let outcome = run_bounded_program(request)
        .await
        .expect("capture-off run finishes");
    assert_eq!(outcome.status, Some(0));
    assert_eq!(outcome.stdout, "");
    assert_eq!(outcome.stderr, "");
    let _ = tree;
}

#[test]
fn process_status_and_injected_ordering_cover_the_listing_branches() {
    let status: &str = "Name:\tcat\nVmRSS:\t   12 kB\nVmSize: 5 kB extra\nVmPeak: x kB\nVmHWM: 9\n";
    assert_eq!(status_field(status, "VmRSS"), Some(12 * 1_024));
    assert_eq!(status_field(status, "VmSize"), None);
    assert_eq!(status_field(status, "VmPeak"), None);
    assert_eq!(status_field(status, "VmHWM"), Some(9));
    assert_eq!(status_field(status, "NoSuchField"), None);
    let tree = scratch_dir("process-order-");
    let scope: PathBuf = tree.path().join("scope.scope");
    fs::create_dir_all(scope.join("container")).expect("scope directories exist");
    fs::write(scope.join("cgroup.procs"), "10\n20\n30\n").expect("list writes");
    fs::write(scope.join("container/cgroup.procs"), "20\n40\n").expect("child list writes");
    let mut seen: Vec<String> = Vec::new();
    let mut read_process = |pid: &str| -> std::io::Result<Option<GateChildProcessRead>> {
        seen.push(pid.to_owned());
        let rss: u64 = match pid {
            "10" => 100,
            "20" => 300,
            "30" => 200,
            "40" => 50,
            _ => 0,
        };
        return Ok(Some(GateChildProcessRead {
            label: format!("program {pid}"),
            rss_bytes: rss,
        }));
    };
    let heaviest = container_processes_with(scope.as_path(), 2, &mut read_process)
        .expect("container processes read");
    assert_eq!(seen, vec!["10", "20", "30", "40"]);
    assert_eq!(heaviest.len(), 2);
    assert_eq!(heaviest[0].pid, 20);
    assert_eq!(heaviest[1].pid, 30);
    assert_eq!(heaviest[0].label, "program 20");
}
