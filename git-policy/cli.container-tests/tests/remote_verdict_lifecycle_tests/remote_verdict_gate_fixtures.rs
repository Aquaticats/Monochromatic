//! Shared fixtures of the gate and fetch lifecycle tests.

use std::path::PathBuf;

use git_policy_cli_container_tests::remote_prepare_gate_script_words::{
    RENTED_GATE_CHECK_TASKS,
    check_source_name_of,
};
use git_policy_cli_container_tests::remote_verdict_gate::{
    RemoteGateCall,
    RemoteGateEnvironment,
};
use git_policy_cli_container_tests::rented_commit_source::RentedCommitSource;

use crate::remote_verdict_support::FakeMachine;

pub fn stamped(
    seconds: i64,
    line: &str,
) -> String {
    return format!("{seconds} {line}\n");
}

pub fn gate_log_of(status: i32) -> String {
    let mut text: String = String::new();
    text.push_str(stamped(1_796_091_001, "PID NAMESPACE CONTROLS RAN: 4 of 4").as_str());
    text.push_str(stamped(1_796_091_002, "GATE-PODMAN-SHADOW=/home/ubuntu/.local/bin/podman RESOLVED=/home/ubuntu/git-policy-cli-rented/podman-shadow/monochromatic-podman-shadow-0.1.0-alpha.4-x86_64-unknown-linux-gnu/podman-shadow VERSION=0.1.0-alpha.4 PODMAN_VERSION=6.2.1").as_str());
    text.push_str(stamped(1_796_091_003, "stage clippy: 62 s, status 0").as_str());
    text.push_str(stamped(1_796_091_004, format!("GATE-END={status}").as_str()).as_str());
    return text;
}

/// The checks' log where every check of `test.unit` ends with the first status
/// and the type check with the second.
pub fn checks_log_of(statuses: [i32; 2]) -> String {
    let mut text: String = String::new();
    for &task in RENTED_GATE_CHECK_TASKS {
        let name: String = check_source_name_of(task);
        let status: i32 = if name == "lint.types" {
            statuses[1]
        } else {
            statuses[0]
        };
        text.push_str(
            stamped(
                1_796_091_005,
                format!("CHECKS-END: {name} {status}").as_str(),
            )
            .as_str(),
        );
    }
    return text;
}

pub fn call_of(
    argv: &[&str],
    root: PathBuf,
    log_dir: PathBuf,
    commit_source: Option<RentedCommitSource>,
) -> RemoteGateCall {
    return RemoteGateCall {
        argv: argv.iter().map(|word| return word.to_string()).collect(),
        root: root.clone(),
        log_dir,
        commit_source,
        environment: RemoteGateEnvironment {
            backend_env: None,
            ovh_flavor_env: None,
            provider_records_directory: root.join("provider-records"),
        },
    };
}

pub fn push_source() -> Option<RentedCommitSource> {
    return Some(RentedCommitSource::Push {
        reason: String::from("fixture commit source"),
    });
}

pub fn machine_with_files(
    gate_log: &str,
    checks_log: &str,
) -> FakeMachine {
    let mut machine = FakeMachine::default();
    machine
        .pull_files
        .insert(String::from("rented-checks.log"), checks_log.to_string());
    if !gate_log.is_empty() {
        machine
            .pull_files
            .insert(String::from("rented-gate.log"), gate_log.to_string());
        machine.pull_files.insert(
            String::from("rented-samples.txt"),
            stamped(1_796_091_002, "4321 "),
        );
        machine.pull_files.insert(
            String::from("rented-timeline.log"),
            format!(
                "{}{}",
                stamped(1_796_091_000, "gate-start"),
                stamped(1_796_091_004, "gate-status")
            ),
        );
    }
    return machine;
}
