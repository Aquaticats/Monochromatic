//! Sidecar controls for the captured local image and pull cases.

use serde_json::Value;

use crate::gate_checks_fixture_support::string_list;
use crate::gate_checks_test_base_fixture_support::{
    ScriptedResponse,
    ScriptedTestBaseLayers,
    exit_response,
    fixed_values,
    test_base_fixture,
};
use crate::gate_checks_test_base_image::{
    PulledCachyos,
    local_image_ids,
    pull_cachyos_latest,
};
use crate::gate_checks_test_base_layers::TestBaseError;
use crate::gate_checks_test_base_mirror_support::{
    assert_error_matches,
    assert_records_match,
    make_mirror,
};

fn case_responses(
    name: &str,
    image_id: &str,
    cachyos_image: &str,
) -> Vec<ScriptedResponse> {
    return match name {
        "accepted-local-id-with-prefix" => vec![exit_response(
            0,
            format!("sha256:{image_id}\n").as_str(),
            "",
        )],
        "accepted-local-id-without-prefix" => {
            vec![exit_response(0, format!("{image_id}\n").as_str(), "")]
        }
        "accepted-local-id-missing-image" => vec![exit_response(1, "", "Error: image not known\n")],
        "accepted-local-id-empty-output" => vec![exit_response(0, "\n", "")],
        "accepted-pull-success" => vec![
            exit_response(0, format!(" {cachyos_image} \n").as_str(), ""),
            exit_response(0, "", ""),
            exit_response(0, format!("sha256:{image_id}\n").as_str(), ""),
        ],
        "accepted-pull-failed-local-copy-kept" => vec![
            exit_response(0, format!("{cachyos_image}\n").as_str(), ""),
            exit_response(1, "", "network down\n"),
            exit_response(0, format!("sha256:{image_id}\n").as_str(), ""),
        ],
        "rejected-pull-failed-no-local-copy" => vec![
            exit_response(0, format!("{cachyos_image}\n").as_str(), ""),
            exit_response(1, "", "network down\n"),
            exit_response(1, "", "no such image\n"),
        ],
        "rejected-resolver-printed-no-image" => vec![exit_response(0, "  \n", "")],
        "rejected-resolver-failed" => vec![exit_response(2, "", "resolver bad\n")],
        other => panic!("unhandled local or pull case {other}"),
    };
}

#[test]
fn local_image_cases_match_the_fixture() {
    let fixture: Value = test_base_fixture();
    let (image_id, cachyos_image, _limits) = fixed_values(&fixture);
    let cases: &Vec<Value> = fixture["localImageCases"]
        .as_array()
        .expect("local image cases are a list");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let mirror = make_mirror(name, "fixture", false);
        let responses = case_responses(name, image_id.as_str(), cachyos_image.as_str());
        let layer = ScriptedTestBaseLayers::new(responses, mirror.scratch.path().to_path_buf());
        let ids: Vec<String> =
            local_image_ids("localhost/example:tag", &layer).expect("local image inspect answers");
        assert_eq!(
            ids,
            string_list(&case["outcome"]["value"]),
            "{name}: local image ids"
        );
        assert_records_match(
            &layer,
            &case["recordedInvocations"],
            mirror.root.as_str(),
            name,
        );
    }
}

#[test]
fn pull_cases_match_the_fixture() {
    let fixture: Value = test_base_fixture();
    let (image_id, cachyos_image, _limits) = fixed_values(&fixture);
    let cases: &Vec<Value> = fixture["pullCases"]
        .as_array()
        .expect("pull cases are a list");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let mirror = make_mirror(name, "fixture", false);
        let responses = case_responses(name, image_id.as_str(), cachyos_image.as_str());
        let layer = ScriptedTestBaseLayers::new(responses, mirror.scratch.path().to_path_buf());
        let warned_cell = std::cell::RefCell::new(Vec::<String>::new());
        let mut warn = |line: &str| {
            warned_cell.borrow_mut().push(line.to_string());
        };
        let result: Result<PulledCachyos, TestBaseError> =
            pull_cachyos_latest(&mirror.locations, &layer, &mut warn);
        let expected: &Value = &case["outcome"];
        let expected_ok: bool = expected["ok"].as_bool().expect("outcome ok");
        match result {
            Ok(pulled) => {
                assert!(expected_ok, "{name}: expected refusal");
                assert_eq!(
                    pulled.cachyos_image,
                    expected["value"]["cachyosImage"]
                        .as_str()
                        .expect("cachyosImage")
                );
                assert_eq!(
                    pulled.cachyos_image_id,
                    expected["value"]["cachyosImageId"]
                        .as_str()
                        .expect("cachyosImageId")
                );
            }
            Err(error) => {
                assert!(!expected_ok, "{name}: expected success");
                assert_error_matches(&error, &expected["error"], mirror.root.as_str(), name);
            }
        }
        assert_eq!(
            warned_cell.into_inner(),
            string_list(&case["warned"]),
            "{name}: warned lines"
        );
        assert_records_match(
            &layer,
            &case["recordedInvocations"],
            mirror.root.as_str(),
            name,
        );
    }
}
