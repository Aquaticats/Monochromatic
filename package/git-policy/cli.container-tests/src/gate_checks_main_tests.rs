//! Sidecar controls for the captured gate main cases.

use serde_json::Value;

use crate::gate_checks_fixture_support::{
    read_fixture_json,
    string_list,
};
use crate::gate_checks_main::{
    GATE_REFUSAL_EXIT_CODE,
    GateMainFailure,
    UnexpectedFailure,
    print_line_to,
    run_gate_main,
};
use crate::gate_verdict_error::NativeGateError;

/// Run one fixture case through `run_gate_main`.
async fn run_case(case: &Value) -> (Result<i32, UnexpectedFailure>, Vec<String>) {
    let name: &str = case["name"].as_str().expect("case name is a string");
    let input: &Value = &case["input"];
    let reported_cell = std::cell::RefCell::new(Vec::<String>::new());
    let result: Result<i32, UnexpectedFailure> = match name {
        "accepted-status-is-returned" => {
            let status: i32 = input["mainReturns"].as_i64().expect("mainReturns is whole") as i32;
            let mut report = |line: &str| {
                reported_cell.borrow_mut().push(line.to_string());
            };
            run_gate_main(
                || {
                    return async move {
                        return Ok(status);
                    };
                },
                &mut report,
            )
            .await
        }
        "rejected-refusal-is-reported-and-one" => {
            let mut report = |line: &str| {
                reported_cell.borrow_mut().push(line.to_string());
            };
            run_gate_main(
                || {
                    return async {
                        return Err(GateMainFailure::Refusal(NativeGateError::new(
                            "a refusal sentence",
                        )));
                    };
                },
                &mut report,
            )
            .await
        }
        "rejected-other-error-is-rethrown" => {
            let mut report = |line: &str| {
                reported_cell.borrow_mut().push(line.to_string());
            };
            run_gate_main(
                || {
                    return async {
                        return Err(GateMainFailure::Unexpected(UnexpectedFailure {
                            name: String::from("Error"),
                            message: String::from("defect sentence"),
                        }));
                    };
                },
                &mut report,
            )
            .await
        }
        "rejected-plain-value-is-rethrown" => {
            let mut report = |line: &str| {
                reported_cell.borrow_mut().push(line.to_string());
            };
            run_gate_main(
                || {
                    return async {
                        return Err(GateMainFailure::Unexpected(UnexpectedFailure {
                            name: String::from("string"),
                            message: String::from("plain thrown value"),
                        }));
                    };
                },
                &mut report,
            )
            .await
        }
        other => panic!("unhandled main fixture case {other}"),
    };
    return (result, reported_cell.into_inner());
}

#[test]
fn refusal_exit_status_matches_the_fixture_constant() {
    let fixture: Value = read_fixture_json("main.json");
    assert_eq!(
        i64::from(GATE_REFUSAL_EXIT_CODE),
        fixture["constants"]["gateRefusalExitCode"]
            .as_i64()
            .expect("exit status is a number")
    );
}

#[tokio::test]
async fn gate_main_cases_match_the_fixture() {
    let fixture: Value = read_fixture_json("main.json");
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("cases are a list");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name is a string");
        if name == "accepted-print-line-writes-one-line-each" {
            continue;
        }
        let (result, reported) = run_case(case).await;
        let expected: &Value = &case["outcome"];
        if expected.get("caught").is_some() {
            let caught = match result {
                Ok(status) => panic!("{name}: expected failure, got status {status}"),
                Err(unexpected) => unexpected,
            };
            let expected_error: &Value = &expected["caught"]["error"];
            assert_eq!(
                caught.name,
                expected_error["name"]
                    .as_str()
                    .expect("error name is a string"),
                "{name}: error name"
            );
            assert_eq!(
                caught.message,
                expected_error["message"]
                    .as_str()
                    .expect("error message is a string"),
                "{name}: error message"
            );
        } else {
            let status: i32 = match result {
                Ok(value) => value,
                Err(unexpected) => panic!("{name}: unexpected failure {unexpected}"),
            };
            assert_eq!(
                i64::from(status),
                expected["result"].as_i64().expect("result is a number"),
                "{name}: status"
            );
        }
        let expected_reported: Vec<String> = string_list(&expected["reported"]);
        assert_eq!(reported, expected_reported, "{name}: reported lines");
    }
}

#[test]
fn print_line_writes_the_captured_lines() {
    let fixture: Value = read_fixture_json("main.json");
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("cases are a list");
    let case: &Value = cases
        .iter()
        .find(|entry| {
            return entry["name"].as_str() == Some("accepted-print-line-writes-one-line-each");
        })
        .expect("print line case exists");
    let expected_lines: Vec<String> = string_list(&case["outcome"]["printed"]);
    let mut output: Vec<u8> = Vec::new();
    for line in &expected_lines {
        print_line_to(line.as_str(), &mut output).expect("line writes");
    }
    let written: String = String::from_utf8(output).expect("UTF-8 output");
    assert_eq!(written, format!("{}\n", expected_lines.join("\n")));
}
