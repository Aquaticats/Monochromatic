//! Replay of the main entry refusal fixture group.

use std::path::PathBuf;

use git_policy_cli_container_tests::remote_verdict_error::RemoteVerdictError;
use git_policy_cli_container_tests::remote_verdict_gate::{
    RemoteGateCall,
    RemoteGateEnvironment,
    remote_gate_main,
};
use git_policy_cli_container_tests::rented_commit_source::RentedCommitSource;
use serde_json::Value;

use crate::remote_verdict_support::{
    FakeMachine,
    RecordingConsole,
    scratch_dir,
    strings,
};

fn replay_main_refusal(
    input: &Value,
    expected: &Value,
) {
    let scratch = scratch_dir("main-refusal");
    let argv: Vec<String> = strings(&input["argv"]);
    let log_dir: PathBuf = scratch.path().join("logs-not-made");
    let call = RemoteGateCall {
        argv,
        root: scratch.path().join("root"),
        log_dir: log_dir.clone(),
        commit_source: Some(RentedCommitSource::Push {
            reason: String::from("fixture commit source"),
        }),
        environment: RemoteGateEnvironment {
            backend_env: None,
            ovh_flavor_env: None,
            provider_records_directory: scratch.path().join("provider-records"),
        },
    };
    let machine = FakeMachine::default();
    let mut console = RecordingConsole::new(Vec::new(), 0);
    let result = remote_gate_main(&machine, &call, &mut console);
    assert_eq!(expected["refused"].as_bool(), Some(true));
    let error: RemoteVerdictError = result.expect_err("main refuses");
    assert_eq!(expected["errorName"].as_str(), Some(error.name()));
    assert_eq!(expected["errorMessage"].as_str(), Some(error.message()));
    assert!(
        machine.calls.borrow().order.is_empty(),
        "no machine operation runs on a refused call"
    );
    assert!(!log_dir.exists(), "log folder is not made on a refusal");
}

/// Replay one main case,
/// answering whether it was handled.
pub fn replay(
    group: &str,
    operation: &str,
    input: &Value,
    expected: &Value,
) -> bool {
    if group != "main" {
        return false;
    }
    assert_eq!(operation, "main");
    replay_main_refusal(input, expected);
    return true;
}
