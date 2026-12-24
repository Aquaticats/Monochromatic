//! What:
//!  Replays the captured evidence directory,
//!  appended log and container ID cases against the Rust port.
//! Why:
//!  The peak reader finds a gate's evidence directory and both container IDs through these.

/// Import the shared fixture helpers.
use super::gate_measurements_case_support::{
    error_outcome,
    json_object,
    target_scratch,
    write_entries,
};
/// Import the evidence directory,
/// appended log and container ID readers.
use git_policy_cli_container_tests::gate_measurements_evidence::{
    appended_log_text,
    evidence_directory_of,
    read_container_id,
};
/// Import the container role type.
use git_policy_cli_container_tests::gate_measurements_types::GateContainerRole;
/// Import serde's JSON value type.
use serde_json::Value;
/// Import path types.
use std::path::PathBuf;

/// Replay one evidence directory case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// evidenceDirectoryOf({ logText })
/// ```
fn replay_directory(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let log_text: &str = input["logText"].as_str().expect("logText is a string");
    let actual: Value = match evidence_directory_of(log_text) {
        Some(path) => json_object(vec![
            ("kind", Value::String(String::from("path"))),
            ("path", Value::String(path)),
        ]),
        None => json_object(vec![("kind", Value::String(String::from("none")))]),
    };
    assert_eq!(actual, *expected, "{id}");
}

/// Replay one appended log text case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// appendedLogText({ logPath, fromByte })
/// ```
fn replay_appended_log(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let tree = target_scratch("append-");
    let root_text: String = tree.path().to_string_lossy().into_owned();
    let entries = input
        .get("entries")
        .map(super::gate_measurements_case_support::array)
        .unwrap_or(&[]);
    write_entries(
        tree.path(),
        entries,
        &[("{{CASE_DIR}}", root_text.as_str())],
    );
    let from_byte: u64 = input["fromByte"].as_u64().expect("fromByte is a number");
    let log_path: PathBuf = tree.path().join("gate.log");
    let actual: Value = match appended_log_text(log_path.as_path(), from_byte) {
        Ok(appended) => json_object(vec![
            ("ok", Value::Bool(true)),
            ("text", Value::String(appended.text)),
            ("fromByte", Value::from(appended.from_byte)),
        ]),
        Err(error) => error_outcome(&error),
    };
    assert_eq!(actual, *expected, "{id}");
}

/// Replay one container ID file case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readContainerId({ evidence, role })
/// ```
fn replay_container_id(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let tree = target_scratch("cid-");
    let root_text: String = tree.path().to_string_lossy().into_owned();
    let entries = input
        .get("entries")
        .map(super::gate_measurements_case_support::array)
        .unwrap_or(&[]);
    write_entries(
        tree.path(),
        entries,
        &[("{{CASE_DIR}}", root_text.as_str())],
    );
    let role_text: &str = input["role"].as_str().expect("role is a string");
    let role: GateContainerRole = GateContainerRole::from_name(role_text).expect("known role");
    let evidence: Option<String> = match input.get("evidencePath") {
        Some(Value::String(relative)) => {
            let path: PathBuf = tree.path().join(relative);
            Some(path.to_string_lossy().into_owned())
        }
        _ => None,
    };
    let actual: Value = match read_container_id(evidence.as_deref(), role) {
        Ok(Some(found)) => json_object(vec![
            ("ok", Value::Bool(true)),
            ("kind", Value::String(String::from("id"))),
            ("id", Value::String(found)),
        ]),
        Ok(None) => json_object(vec![
            ("ok", Value::Bool(true)),
            ("kind", Value::String(String::from("none"))),
        ]),
        Err(error) => error_outcome(&error),
    };
    assert_eq!(actual, *expected, "{id}");
}

/// Replay one evidence operation,
/// answering whether this module handled it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// switch (operation) { ... }
/// ```
pub fn replay(
    operation: &str,
    input: &Value,
    expected: &Value,
    id: &str,
) -> bool {
    match operation {
        "evidenceDirectoryOf" => replay_directory(input, expected, id),
        "appendedLogText" => replay_appended_log(input, expected, id),
        "readContainerId" => replay_container_id(input, expected, id),
        _ => return false,
    }
    return true;
}
