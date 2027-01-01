//! Replays the captured verification-checks CLI cases with native stand-ins.

use crate::bounded_check_command_cli_case_runner::{
    run_case,
    sorted_array_strings,
    sorted_json_values,
};
use crate::bounded_check_command_fixture_support::{
    fixture_environment,
    install_stand_ins,
    normalize_units,
    prepare_base,
    read_argument_calls,
    read_fixture,
    recorded_units,
    scratch_dir,
};
use serde_json::Value;
use std::collections::BTreeMap;
use std::process::{
    Command,
    Stdio,
};
use std::time::{
    Duration,
    SystemTime,
    UNIX_EPOCH,
};

#[test]
fn captured_cli_cases_match() {
    let fixture: Value = read_fixture("ts-checks-cases.json");
    for case in fixture["cases"].as_array().expect("CLI cases") {
        let name: &str = case["name"].as_str().expect("case name");
        if case["input"].get("simultaneousRuns").is_some() {
            continue;
        }
        let actual: Value = run_case(case);
        let expected: &Value = &case["expected"];
        assert_eq!(actual["status"], expected["status"], "{name}: status");
        assert_eq!(actual["timedOut"], expected["timedOut"], "{name}: timedOut");
        assert_eq!(actual["stdout"], expected["stdout"], "{name}: stdout");
        assert_eq!(actual["stderr"], expected["stderr"], "{name}: stderr");
        assert_eq!(actual["answers"], expected["answers"], "{name}: answers");
        assert_eq!(
            actual["scratchEntries"], expected["scratchEntries"],
            "{name}: scratch entries"
        );
        assert_eq!(
            sorted_array_strings(&actual["starts"]),
            sorted_array_strings(&expected["starts"]),
            "{name}: starts"
        );
        assert_eq!(
            sorted_json_values(actual["pantsCalls"].as_array().expect("pants calls")),
            sorted_json_values(expected["pantsCalls"].as_array().expect("expected calls")),
            "{name}: pants calls"
        );
        assert_eq!(
            actual["gitCalls"], expected["gitCalls"],
            "{name}: git calls"
        );
        if name.contains("outlasts its deadline") {
            let stops: &Vec<Value> = actual["systemctlCalls"]
                .as_array()
                .expect("systemctl calls list");
            assert_eq!(stops.len(), 1, "{name}: one scope stop");
            let stop_words: Vec<String> = stops[0]
                .as_array()
                .expect("stop words list")
                .iter()
                .map(|word| return word.as_str().expect("stop word text").to_owned())
                .collect();
            assert!(
                stop_words
                    .iter()
                    .any(|word| return word == "--kill-whom=all"),
                "{name}: {stop_words:?}"
            );
            assert!(
                stop_words
                    .iter()
                    .any(|word| return word.starts_with("gpc-check-package-hangs-")),
                "{name}: {stop_words:?}"
            );
        }
    }
}

#[test]
fn two_simultaneous_runs_get_distinct_scope_names() {
    let fixture: Value = read_fixture("ts-checks-cases.json");
    let case: &Value = fixture["cases"]
        .as_array()
        .expect("CLI cases")
        .iter()
        .find(|entry| return entry["input"].get("simultaneousRuns").is_some())
        .expect("simultaneous case exists");
    let expected: &Value = &case["expected"];
    let scratch = scratch_dir("cli-simultaneous-");
    prepare_base(scratch.path());
    let stand_in_directory = scratch.path().join("stand-in");
    let bin_directory = install_stand_ins(
        stand_in_directory.as_path(),
        &["systemd-run", "systemctl", "pants"],
    );
    let path_value: String = format!("{}:/usr/bin:/bin", bin_directory.to_string_lossy());
    let mut environment: BTreeMap<String, String> =
        fixture_environment(scratch.path(), path_value.as_str());
    environment.insert(
        String::from("CHECK_STAND_IN_DIR"),
        stand_in_directory.to_string_lossy().into_owned(),
    );
    let arguments: Vec<String> = vec![
        String::from("--worktree"),
        scratch.path().to_string_lossy().into_owned(),
        String::from("//package/a:b"),
    ];
    let now_millis: u128 = match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => duration.as_millis(),
        Err(_error) => 0,
    };
    let wait_millis: u64 = (1_000 - (now_millis % 1_000) + 100) as u64;
    std::thread::sleep(Duration::from_millis(wait_millis));
    let spawn = || -> std::process::Child {
        return Command::new(env!("CARGO_BIN_EXE_run_verification_checks"))
            .args(arguments.as_slice())
            .current_dir(scratch.path())
            .env_clear()
            .envs(&environment)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("verification checks binary starts");
    };
    let first = spawn();
    let second = spawn();
    let first_output = first.wait_with_output().expect("first wait");
    let second_output = second.wait_with_output().expect("second wait");
    let mut statuses: Vec<u64> = vec![
        first_output.status.code().unwrap_or(-1) as u64,
        second_output.status.code().unwrap_or(-1) as u64,
    ];
    statuses.sort();
    let expected_statuses: Vec<u64> = expected["statuses"]
        .as_array()
        .expect("expected statuses")
        .iter()
        .map(|value| return value.as_u64().expect("status number"))
        .collect();
    assert_eq!(statuses, expected_statuses);
    assert!(
        String::from_utf8_lossy(first_output.stdout.as_slice()).contains("//package/a:b: exit 0")
    );
    assert!(
        String::from_utf8_lossy(second_output.stdout.as_slice()).contains("//package/a:b: exit 0")
    );
    let starts: Vec<Vec<String>> =
        read_argument_calls(stand_in_directory.join("systemd-run.jsonl").as_path());
    let units: Vec<String> = recorded_units(&starts);
    let raw_units: Vec<String> = starts
        .iter()
        .map(|call| {
            return call
                .iter()
                .find(|word| return word.starts_with("--unit="))
                .cloned()
                .expect("unit argument");
        })
        .collect();
    assert_eq!(
        raw_units.len() as u64,
        expected["unitCount"].as_u64().expect("unit count")
    );
    let distinct: bool = raw_units.len() == units.len();
    assert_eq!(
        distinct,
        expected["unitsDistinct"].as_bool().expect("distinct")
    );
    let mut normalized_units: Vec<String> = raw_units
        .iter()
        .map(|word| return normalize_units(word.as_str(), &units))
        .collect();
    normalized_units.sort();
    let expected_units: Vec<String> = expected["normalizedUnits"]
        .as_array()
        .expect("expected units")
        .iter()
        .map(|value| return value.as_str().expect("unit text").to_string())
        .collect();
    assert_eq!(normalized_units, expected_units);
    let normalized_starts: Value = Value::Array(
        starts
            .iter()
            .map(|call| {
                let words: Vec<String> = call
                    .iter()
                    .map(|word| return normalize_units(word.as_str(), &units))
                    .collect();
                return Value::Array(words.into_iter().map(Value::String).collect());
            })
            .collect(),
    );
    assert_eq!(
        sorted_array_strings(&normalized_starts),
        sorted_array_strings(&expected["startsThroughSeparator"])
    );
}
