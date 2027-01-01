//! What:
//!  Replays the captured peak CLI output and rejection cases against the Rust binary.
//! Why:
//!  The command's closing line,
//!  deadline behavior and missing-option refusal are the user-facing contract.

/// Import the shared fixture helpers.
use super::gate_measurements_case_support::{
    json_object,
    normalize_case_dir,
    target_scratch,
    write_fixture_run,
};
/// Import the CLI usage sentence.
use git_policy_cli_container_tests::gate_measurements_peaks_cli::USAGE;
/// Import serde's JSON value type.
use serde_json::Value;
/// Import filesystem calls for the fixture tree.
use std::fs;
/// Import path types.
use std::path::PathBuf;
/// Import process spawning for the compiled binary.
use std::process::Command;

/// Replay one peak CLI case or rejection case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawn(node, [native-gate-container-peaks, ...args])
/// ```
fn replay_cli(
    operation: &str,
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let tree = target_scratch("cli-");
    let root_tree: PathBuf = tree.path().join("tree");
    fs::create_dir_all(&root_tree).expect("fixture tree is made");
    let log_path: PathBuf = write_fixture_run(root_tree.as_path());
    let out_path: PathBuf = root_tree.join("peaks.jsonl");
    let mut arguments: Vec<String> = vec![
        String::from("--log"),
        log_path.to_string_lossy().into_owned(),
    ];
    if operation == "peaksCli" {
        let interval: u64 = input["intervalMilliseconds"].as_u64().unwrap_or(1);
        let deadline_seconds: u64 = input["deadlineSeconds"].as_u64().unwrap_or(0);
        arguments.extend([
            String::from("--out"),
            out_path.to_string_lossy().into_owned(),
            String::from("--interval-ms"),
            interval.to_string(),
            String::from("--deadline-seconds"),
            deadline_seconds.to_string(),
        ]);
    }
    let output = Command::new(env!("CARGO_BIN_EXE_gate_measurements_peaks"))
        .args(arguments)
        .output()
        .expect("gate measurements peaks binary starts");
    let status: i64 = match output.status.code() {
        Some(code) => i64::from(code),
        None => -1,
    };
    let stdout: String = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    let actual: Value = if operation == "peaksCli" {
        json_object(vec![
            ("status", Value::from(status)),
            (
                "stdout",
                Value::String(normalize_case_dir(stdout.as_str(), tree.path())),
            ),
            (
                "stderr",
                Value::String(normalize_case_dir(stderr.as_str(), tree.path())),
            ),
            ("outExists", Value::Bool(out_path.exists())),
        ])
    } else {
        json_object(vec![
            ("status", Value::from(status)),
            ("stdout", Value::String(stdout)),
            ("stderrContainsUsage", Value::Bool(stderr.contains(USAGE))),
        ])
    };
    assert_eq!(actual, *expected, "{id}");
}

/// Replay one CLI operation,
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
        "peaksCli" | "peaksCliRejection" => replay_cli(operation, input, expected, id),
        _ => return false,
    }
    return true;
}
