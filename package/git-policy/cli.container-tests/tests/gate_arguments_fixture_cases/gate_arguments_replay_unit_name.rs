//! Replays the error and gate unit-name fixture cases.

use std::process::Command;

use git_policy_cli_container_tests::gate_arguments_error::NativeGateError;
use git_policy_cli_container_tests::gate_arguments_unit_name::{
    GATE_UNIT_NAME_PREFIX,
    LocalParts,
    gate_label_on_main_tip,
    gate_label_problems,
    gate_label_stem,
    gate_unit_name,
    local_stamp_from_parts,
};
use serde_json::Number;
use serde_json::Value;

use super::gate_arguments_fixture_support::{
    object_of,
    string_array,
    text_at,
};

/// Build a signed JSON number.
fn signed_number(value: i64) -> Value {
    return Value::Number(Number::from(value));
}

/// Parse one stamp into the fixture's local-parts record.
fn local_parts_of_stamp(stamp: &str) -> Value {
    let year: i64 = stamp[0..4].parse::<i64>().expect("year digits");
    let month: i64 = stamp[4..6].parse::<i64>().expect("month digits");
    let day: i64 = stamp[6..8].parse::<i64>().expect("day digits");
    let hour: i64 = stamp[9..11].parse::<i64>().expect("hour digits");
    let minute: i64 = stamp[11..13].parse::<i64>().expect("minute digits");
    let second: i64 = stamp[13..15].parse::<i64>().expect("second digits");
    let sign: char = stamp.chars().nth(15).expect("offset sign");
    let offset_hours: i64 = stamp[16..18].parse::<i64>().expect("offset hour digits");
    let offset_minutes: i64 = stamp[18..20].parse::<i64>().expect("offset minute digits");
    let magnitude: i64 = offset_hours * 60 + offset_minutes;
    let west: i64 = if sign == '-' {
        magnitude
    } else {
        -magnitude
    };
    return object_of(vec![
        ("year", signed_number(year)),
        ("month", signed_number(month)),
        ("day", signed_number(day)),
        ("hour", signed_number(hour)),
        ("minute", signed_number(minute)),
        ("second", signed_number(second)),
        ("offsetMinutes", signed_number(west)),
    ]);
}

/// Replay one error or unit-name case.
pub fn actual_of(
    operation: &str,
    input: &Value,
    id: &str,
) -> Option<Value> {
    match operation {
        "nativeGateError" => {
            let message: &str = text_at(input, "message");
            let error = NativeGateError::new(message);
            let string_form: String = if error.message().is_empty() {
                error.name().to_string()
            } else {
                format!("{}: {}", error.name(), error.message())
            };
            return Some(object_of(vec![
                ("name", Value::String(error.name().to_string())),
                ("message", Value::String(error.message().to_string())),
                ("string", Value::String(string_form)),
                ("isError", Value::Bool(true)),
            ]));
        }
        "constants" => {
            return Some(object_of(vec![(
                "gateUnitNamePrefix",
                Value::String(GATE_UNIT_NAME_PREFIX.to_string()),
            )]));
        }
        "gateLabelProblems" => {
            let label: &str = text_at(input, "label");
            let problems: Vec<String> = gate_label_problems(label);
            return Some(string_array(problems.as_slice()));
        }
        "localStamp" => {
            return Some(local_stamp_case(input, id));
        }
        "gateUnitName" => {
            return Some(Value::String(gate_unit_name(
                text_at(input, "label"),
                text_at(input, "stamp"),
            )));
        }
        "gateLabelStem" => {
            let stem: String = gate_label_stem(text_at(input, "worktree"));
            return Some(Value::String(stem));
        }
        "gateLabelOnMainTip" => {
            let label: String = gate_label_on_main_tip(
                text_at(input, "worktree"),
                text_at(input, "sha"),
            );
            return Some(Value::String(label));
        }
        _ => return None,
    }
}

/// Replay one local timestamp case.
fn local_stamp_case(
    input: &Value,
    id: &str,
) -> Value {
    if let Some(parts_value) = input.get("localParts") {
        let parts: LocalParts = serde_json::from_value::<LocalParts>(parts_value.clone())
            .expect("the fixture local parts match LocalParts");
        let stamp: String = local_stamp_from_parts(&parts);
        let parts_json: Value =
            serde_json::to_value(&parts).expect("LocalParts serializes as the fixture shape");
        return object_of(vec![
            ("stamp", Value::String(stamp)),
            ("localParts", parts_json),
        ]);
    }
    let zone: &str = text_at(input, "timeZone");
    let milliseconds: i64 = input["epochMilliseconds"]
        .as_i64()
        .expect("the fixture epoch milliseconds is a whole number");
    let probe: &str = env!("CARGO_BIN_EXE_gate_arguments_clock_probe");
    let output = Command::new(probe)
        .arg(milliseconds.to_string())
        .env("TZ", zone)
        .output()
        .expect("the clock probe starts");
    assert!(
        output.status.success(),
        "case {id}: clock probe failed: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let stamp: String = String::from_utf8(output.stdout)
        .expect("the probe printed UTF-8")
        .trim()
        .to_string();
    let parts: Value = local_parts_of_stamp(stamp.as_str());
    return object_of(vec![
        ("stamp", Value::String(stamp)),
        ("localParts", parts),
    ]);
}
