//! Sidecar controls for the captured test base entry cases.

use serde_json::Value;

use crate::gate_checks_test_base::{
    ensure_end_to_end_base,
    ensure_test_base,
};
use crate::gate_checks_test_base_fixture_support::{
    ScriptedResponse,
    ScriptedTestBaseLayers,
    exit_response,
    fixed_values,
    test_base_fixture,
};
use crate::gate_checks_test_base_image::{
    PulledCachyos,
    TestBase,
};
use crate::gate_checks_test_base_layers::TestBaseError;
use crate::gate_checks_test_base_mirror_support::{
    assert_error_matches,
    assert_records_match,
    make_mirror,
};

fn ensure_responses(
    name: &str,
    fixture: &Value,
    image_id: &str,
    cachyos_image: &str,
) -> Vec<ScriptedResponse> {
    let built_id: String = fixture["ensureCases"]
        .as_array()
        .expect("ensure cases are a list")
        .iter()
        .find(|entry| return entry["name"].as_str() == Some("accepted-test-base-pulled-and-built"))
        .expect("built case exists")["outcome"]["value"]["id"]
        .as_str()
        .expect("built id is a string")
        .to_string();
    let missing_image: ScriptedResponse = exit_response(1, "", "missing\n");
    return match name {
        "accepted-end-to-end-base-existing-image" => vec![exit_response(
            0,
            format!("sha256:{image_id}\n").as_str(),
            "",
        )],
        "accepted-end-to-end-base-built" => vec![
            missing_image,
            exit_response(0, "pacman\n/usr/local/bin/pacman\n", ""),
            exit_response(0, "", ""),
            exit_response(0, format!("sha256:{image_id}\n").as_str(), ""),
        ],
        "rejected-end-to-end-base-build-failed" => vec![
            missing_image,
            exit_response(0, "pacman\n/usr/local/bin/pacman\n", ""),
            exit_response(2, "", "build bad\n"),
        ],
        "accepted-test-base-existing-image" => vec![exit_response(
            0,
            format!("sha256:{image_id}\n").as_str(),
            "",
        )],
        "accepted-test-base-pulled-and-built" => vec![
            exit_response(0, format!("{cachyos_image}\n").as_str(), ""),
            exit_response(0, "", ""),
            exit_response(0, format!("sha256:{image_id}\n").as_str(), ""),
            missing_image,
            exit_response(0, "pacman\n/usr/local/bin/pacman\n", ""),
            exit_response(0, "", ""),
            exit_response(0, format!("sha256:{built_id}\n").as_str(), ""),
        ],
        "rejected-test-base-built-image-still-missing" => vec![
            exit_response(0, format!("{cachyos_image}\n").as_str(), ""),
            exit_response(0, "", ""),
            exit_response(0, format!("sha256:{image_id}\n").as_str(), ""),
            missing_image,
            exit_response(0, "pacman\n/usr/local/bin/pacman\n", ""),
            exit_response(0, "", ""),
            exit_response(1, "", "missing\n"),
        ],
        "rejected-test-base-pull-failed-no-local-copy" => vec![
            exit_response(0, format!("{cachyos_image}\n").as_str(), ""),
            exit_response(1, "", "network down\n"),
            exit_response(1, "", "no such image\n"),
        ],
        "rejected-test-base-no-lock"
        | "rejected-test-base-malformed-lock"
        | "rejected-test-base-lock-holds-no-toolchain"
        | "rejected-test-base-missing-containerfile" => Vec::new(),
        other => panic!("unhandled ensure case {other}"),
    };
}

fn mirror_options(name: &str) -> (&'static str, bool) {
    return match name {
        "rejected-test-base-no-lock" => ("missing", false),
        "rejected-test-base-malformed-lock" => ("malformed", false),
        "rejected-test-base-lock-holds-no-toolchain" => ("empty-toolchain", false),
        "rejected-test-base-missing-containerfile" => ("fixture", true),
        _ => ("fixture", false),
    };
}

#[test]
fn ensure_cases_match_the_fixture() {
    let fixture: Value = test_base_fixture();
    let (image_id, cachyos_image, limits) = fixed_values(&fixture);
    let cases: &Vec<Value> = fixture["ensureCases"]
        .as_array()
        .expect("ensure cases are a list");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let (lock_mode, omit_containerfile) = mirror_options(name);
        let mirror = make_mirror(name, lock_mode, omit_containerfile);
        let responses: Vec<ScriptedResponse> =
            ensure_responses(name, &fixture, image_id.as_str(), cachyos_image.as_str());
        let layer = ScriptedTestBaseLayers::new(responses, mirror.scratch.path().to_path_buf());
        let explicit_source = PulledCachyos {
            cachyos_image: cachyos_image.clone(),
            cachyos_image_id: image_id.clone(),
        };
        let uses_pull: bool = name == "accepted-test-base-pulled-and-built"
            || name == "rejected-test-base-built-image-still-missing"
            || name == "rejected-test-base-pull-failed-no-local-copy";
        let source_option: Option<&PulledCachyos> = if uses_pull {
            None
        } else {
            Some(&explicit_source)
        };
        let warned_cell = std::cell::RefCell::new(Vec::<String>::new());
        let mut warn = |line: &str| {
            warned_cell.borrow_mut().push(line.to_string());
        };
        let result: Result<TestBase, TestBaseError> = if name.contains("end-to-end") {
            ensure_end_to_end_base(&limits, source_option, &mirror.locations, &layer, &mut warn)
        } else {
            ensure_test_base(&limits, source_option, &mirror.locations, &layer, &mut warn)
        };
        let expected: &Value = &case["outcome"];
        let expected_ok: bool = expected["ok"].as_bool().expect("outcome ok");
        match result {
            Ok(base) => {
                assert!(expected_ok, "{name}: expected refusal");
                let expected_value: &Value = &expected["value"];
                assert_eq!(base.id, expected_value["id"].as_str().expect("id"));
                assert_eq!(base.tag, expected_value["tag"].as_str().expect("tag"));
                assert_eq!(
                    base.built,
                    expected_value["built"].as_bool().expect("built")
                );
                assert_eq!(
                    base.cachyos_image,
                    expected_value["cachyosImage"]
                        .as_str()
                        .expect("cachyosImage")
                );
                assert_eq!(
                    base.cachyos_image_id,
                    expected_value["cachyosImageId"]
                        .as_str()
                        .expect("cachyosImageId")
                );
            }
            Err(error) => {
                assert!(!expected_ok, "{name}: expected success");
                assert_error_matches(&error, &expected["error"], mirror.root.as_str(), name);
            }
        }
        assert!(
            warned_cell.into_inner().is_empty(),
            "{name}: no warning expected"
        );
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
fn building_a_base_mounts_the_shared_pacman_mirror_retry_wrapper() {
    let fixture: Value = test_base_fixture();
    let (image_id, cachyos_image, limits) = fixed_values(&fixture);
    let mirror = make_mirror("build-mounts-wrapper", "fixture", false);
    let responses = vec![
        ScriptedResponse {
            status: Some(1),
            signal: None,
            stdout: String::new(),
            stderr: String::from("missing\n"),
        },
        exit_response(0, "pacman\n/usr/local/bin/pacman\n", ""),
        exit_response(0, "", ""),
        exit_response(0, format!("sha256:{image_id}\n").as_str(), ""),
    ];
    let layer = ScriptedTestBaseLayers::new(responses, mirror.scratch.path().to_path_buf());
    let source = PulledCachyos {
        cachyos_image: cachyos_image.clone(),
        cachyos_image_id: image_id.clone(),
    };
    let mut warn = |_line: &str| {};
    let result: Result<TestBase, TestBaseError> =
        ensure_test_base(&limits, Some(&source), &mirror.locations, &layer, &mut warn);
    let base: TestBase = match result {
        Ok(value) => value,
        Err(error) => panic!("ensure_test_base refused: {error}"),
    };
    assert_eq!(base.id, image_id, "the built image ID is handed on");
    let records = layer.records.borrow();
    let contexts = layer.context_paths.borrow();
    assert_eq!(contexts.len(), 1, "one build context is made");
    let context_path: &String = &contexts[0];
    let wrapper_program = mirror
        .locations
        .repository_root
        .join("package/test-harness/core-matrix/src/bin/pacman-mirror-retry-wrapper.ts");
    assert_eq!(
        records.len(),
        4,
        "inspect, wrapper write, build and inspect run"
    );
    assert_eq!(
        records[1].program, "node",
        "the shared wrapper program runs"
    );
    assert_eq!(
        records[1].args,
        vec![
            wrapper_program.to_string_lossy().into_owned(),
            String::from("--directory"),
            context_path.clone(),
        ],
        "the wrapper program writes into the build context"
    );
    let build_arguments: &Vec<String> = &records[2].args;
    let volume_index: usize = build_arguments
        .iter()
        .position(|word| return word == "--volume")
        .expect("the build carries a --volume flag");
    assert_eq!(
        build_arguments.get(volume_index + 1),
        Some(&format!("{context_path}/pacman:/usr/local/bin/pacman:ro")),
        "the build mounts the wrapper over /usr/local/bin/pacman read-only"
    );
    let tag_index: usize = build_arguments
        .iter()
        .position(|word| return word == "--tag")
        .expect("the build carries a tag");
    assert!(
        volume_index < tag_index,
        "the mount stands before the tag argument"
    );
    assert!(
        layer.responses.borrow().is_empty(),
        "every scripted response is consumed"
    );
}
