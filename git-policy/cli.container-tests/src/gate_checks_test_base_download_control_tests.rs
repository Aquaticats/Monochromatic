//! Sidecar controls for the captured download control cases.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::gate_checks_fixture_support::string_list;
use crate::gate_checks_test_base_download_control::{
    DownloadControlError,
    run_download_control,
};
use crate::gate_checks_test_base_fixture_support::{
    ScriptedResponse,
    ScriptedTestBaseLayers,
    exit_response,
    fixed_values,
    test_base_fixture,
};
use crate::gate_checks_test_base_mirror_support::{
    assert_records_match,
    make_mirror,
};

fn built_base_id(fixture: &Value) -> String {
    let cases: &Vec<Value> = fixture["downloadControlCases"]
        .as_array()
        .expect("download cases are a list");
    let case: &Value = cases
        .iter()
        .find(|entry| {
            return entry["name"].as_str()
                == Some("accepted-no-base-image-builds-gate-base-and-control");
        })
        .expect("no-base-image case exists");
    let line: &str = case["outcome"]["logLines"][0]
        .as_str()
        .expect("first log line is a string");
    let open_at: usize = line.find('(').expect("first parenthesis");
    let close_at: usize = line.find(')').expect("closing parenthesis");
    return line[open_at + 1..close_at].to_string();
}

fn control_responses(
    name: &str,
    fixture: &Value,
    image_id: &str,
    cachyos_image: &str,
) -> Vec<ScriptedResponse> {
    return match name {
        "accepted-base-image-build-and-run" => vec![
            exit_response(0, "", ""),
            exit_response(0, "control output line\n\n", " control error line \n"),
        ],
        "accepted-custom-limits-and-run-failed" => {
            vec![exit_response(0, "", ""), exit_response(7, "", "refused\n")]
        }
        "rejected-control-build-failed" => vec![exit_response(2, "", "build bad\n")],
        "rejected-unknown-option"
        | "rejected-extra-argument"
        | "rejected-base-image-without-value"
        | "rejected-invalid-limit-value" => Vec::new(),
        "accepted-no-base-image-builds-gate-base-and-control" => vec![
            exit_response(0, format!("{cachyos_image}\n").as_str(), ""),
            exit_response(0, "", ""),
            exit_response(0, format!("sha256:{image_id}\n").as_str(), ""),
            exit_response(1, "", "missing\n"),
            exit_response(0, "pacman\n/usr/local/bin/pacman\n", ""),
            exit_response(0, "", ""),
            exit_response(
                0,
                format!("sha256:{}\n", built_base_id(fixture)).as_str(),
                "",
            ),
            exit_response(0, "", ""),
            exit_response(0, "ok\n", ""),
        ],
        other => panic!("unhandled download control case {other}"),
    };
}

#[test]
fn download_control_cases_match_the_fixture() {
    let fixture: Value = test_base_fixture();
    let (image_id, cachyos_image, _limits) = fixed_values(&fixture);
    let cases: &Vec<Value> = fixture["downloadControlCases"]
        .as_array()
        .expect("download cases are a list");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let mirror = make_mirror(name, "fixture", false);
        let responses: Vec<ScriptedResponse> =
            control_responses(name, &fixture, image_id.as_str(), cachyos_image.as_str());
        let layer = ScriptedTestBaseLayers::new(responses, mirror.scratch.path().to_path_buf());
        let arguments: Vec<String> = string_list(&case["input"]["args"]);
        let mut environment: BTreeMap<String, String> = BTreeMap::new();
        environment.insert(
            String::from("CONTAINER_LIMIT_DISK_WEIGHT"),
            String::from("off"),
        );
        environment.insert(
            String::from("TMPDIR"),
            String::from("/fixture-inherited-tmp"),
        );
        let out_cell = std::cell::RefCell::new(Vec::<String>::new());
        let err_cell = std::cell::RefCell::new(Vec::<String>::new());
        let mut print_out = |line: &str| {
            out_cell.borrow_mut().push(line.to_string());
        };
        let mut print_error = |line: &str| {
            err_cell.borrow_mut().push(line.to_string());
        };
        let result: Result<i32, DownloadControlError> = run_download_control(
            arguments.as_slice(),
            &environment,
            &mirror.locations,
            &layer,
            &mut print_out,
            &mut print_error,
        );
        let expected: &Value = &case["outcome"];
        let expected_ok: bool = expected["ok"].as_bool().expect("outcome ok");
        match result {
            Ok(status) => {
                assert!(expected_ok, "{name}: expected refusal, got status {status}");
                assert_eq!(
                    i64::from(status),
                    expected["exitCode"].as_i64().expect("exitCode")
                );
                assert_eq!(
                    out_cell.into_inner(),
                    string_list(&expected["logLines"]),
                    "{name}: log lines"
                );
                assert_eq!(
                    err_cell.into_inner(),
                    string_list(&expected["errorLines"]),
                    "{name}: error lines"
                );
            }
            Err(error) => {
                assert!(!expected_ok, "{name}: expected success");
                assert_eq!(
                    error.name(),
                    expected["error"]["name"].as_str().expect("error name"),
                    "{name}: error name"
                );
                assert_eq!(
                    error.message(),
                    expected["error"]["message"]
                        .as_str()
                        .expect("error message"),
                    "{name}: error message"
                );
            }
        }
        assert_records_match(
            &layer,
            &case["recordedInvocations"],
            mirror.root.as_str(),
            name,
        );
        assert!(
            layer.responses.borrow().is_empty(),
            "{name}: every scripted response is consumed"
        );
    }
}

#[test]
fn parse_arguments_refuse_with_the_captured_sentences() {
    let fixture: Value = test_base_fixture();
    for name in [
        "rejected-unknown-option",
        "rejected-extra-argument",
        "rejected-base-image-without-value",
        "rejected-invalid-limit-value",
    ] {
        let cases: &Vec<Value> = fixture["downloadControlCases"]
            .as_array()
            .expect("download cases are a list");
        let case: &Value = cases
            .iter()
            .find(|entry| return entry["name"].as_str() == Some(name))
            .expect("case exists");
        let arguments: Vec<String> = string_list(&case["input"]["args"]);
        let parsed =
            crate::gate_checks_test_base_download_control::parse_download_control_arguments(
                arguments.as_slice(),
            );
        let error: DownloadControlError = match parsed {
            Ok(_) => panic!("{name}: expected refusal"),
            Err(caught) => caught,
        };
        let expected_error: &Value = &case["outcome"]["error"];
        assert_eq!(
            error.name(),
            expected_error["name"].as_str().expect("error name"),
            "{name}: error name"
        );
        assert_eq!(
            error.message(),
            expected_error["message"].as_str().expect("error message"),
            "{name}: error message"
        );
    }
}
