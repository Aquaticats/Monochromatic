//! What:
//!  Shared helpers and constants for replaying the gate peak recording scenarios.
//! Why:
//!  Both-roles and single-role recordings normalize their outcomes and parse lines the same way.

/// Import the shared fixture JSON object builder.
use super::gate_measurements_case_support::json_object;
/// Import the outcome and role types.
use git_policy_cli_container_tests::gate_measurements_peaks_types::GatePeakOutcome;
use git_policy_cli_container_tests::gate_measurements_types::GateContainerRole;
/// Import serde's JSON value type.
use serde_json::Value;
/// Import filesystem reading for recorded lines.
use std::fs;
/// Import path type for the output file.
use std::path::Path;

/// The deterministic process number the injected reader returns.
pub const INJECTED_PID: u64 = 4_242;
/// The injected resident set size in bytes.
pub const INJECTED_RSS: u64 = 4_096;
/// The fixture poll interval in milliseconds.
pub const FIXTURE_INTERVAL_MILLISECONDS: u64 = 20;

/// Build the role-word list one outcome field records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// roles.map((role) => role)
/// ```
pub fn role_list(roles: &[GateContainerRole]) -> Value {
    let mut words: Vec<Value> = Vec::new();
    for role in roles {
        words.push(Value::String(role.as_str().to_string()));
    }
    return Value::Array(words);
}

/// Build the outcome record in the fixture's normalized shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { samples, rolesRead, rolesStillRunning }
/// ```
pub fn outcome_json(outcome: &GatePeakOutcome) -> Value {
    return json_object(vec![
        ("samples", Value::from(outcome.samples)),
        ("rolesRead", role_list(outcome.roles_read.as_slice())),
        (
            "rolesStillRunning",
            role_list(outcome.roles_still_running.as_slice()),
        ),
    ]);
}

/// Parse every JSON line one recording wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFile(outPath).trim().split('\n').map(JSON.parse)
/// ```
pub fn parsed_lines(out_path: &Path) -> Vec<Value> {
    let bytes: Vec<u8> = fs::read(out_path).expect("recording output is readable");
    let text: String = String::from_utf8_lossy(&bytes).into_owned();
    let mut lines: Vec<Value> = Vec::new();
    for raw_line in text.trim().split('\n') {
        lines.push(serde_json::from_str(raw_line).expect("recording line is JSON"));
    }
    return lines;
}
