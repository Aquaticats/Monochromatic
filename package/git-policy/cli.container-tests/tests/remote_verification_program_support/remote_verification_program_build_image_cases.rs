//! Replay of the test image build reference cases.

use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use git_policy_cli_container_tests::container_image_containerfile::wrapper_crates;
use git_policy_cli_container_tests::remote_verdict_error::RemoteVerdictError;
use git_policy_cli_container_tests::remote_verdict_program_operations::BuiltImage;
use git_policy_cli_container_tests::remote_verdict_program_operations::RemoteGateProgramOperations;
use serde_json::Value;

use crate::fixture_support::{
    expected_calls_with_this_machines_build_bounds,
    normalize_string,
    normalized_calls,
    object_value,
    prepare_fixture_repository,
    scratch_dir,
};
use crate::layers_support::build_layers;
use crate::runner_support::{
    environment_pairs,
    error_value,
    link_stand_in,
    printed_of,
    static_answer,
    write_scenario,
};

/// Replay one build the test image case.
fn replay_build_image(
    input: &Value,
    expected: &Value,
) {
    let scratch = scratch_dir("build-image");
    let case_root: &Path = scratch.path();
    let repo_root: PathBuf = case_root.join("fixture-repo");
    prepare_fixture_repository(repo_root.as_path());
    let bin_dir: PathBuf = case_root.join("bin");
    link_stand_in(bin_dir.as_path(), "cargo");
    link_stand_in(bin_dir.as_path(), "podman");
    let mut cargo_answers: Vec<Value> = Vec::new();
    for _crate in wrapper_crates() {
        cargo_answers.push(object_value(vec![(
            "kind",
            Value::String(String::from("cargo-metadata")),
        )]));
    }
    cargo_answers.push(object_value(vec![(
        "kind",
        Value::String(String::from("cargo-vendor")),
    )]));
    let build_status: i64 = input["buildStatus"].as_i64().expect("buildStatus");
    let mut podman_answers: Vec<Value> = vec![static_answer(
        i32::try_from(build_status).expect("build status fits"),
        input["buildStdout"].as_str().unwrap_or(""),
        input["buildStderr"].as_str().unwrap_or(""),
    )];
    if build_status == 0 {
        podman_answers.push(static_answer(
            0,
            input["imageId"].as_str().unwrap_or(""),
            "",
        ));
    }
    let scenario: Value = object_value(vec![
        ("cargo", Value::Array(cargo_answers)),
        ("podman", Value::Array(podman_answers)),
    ]);
    write_scenario(&case_root.join("scenario.json"), &scenario);
    fs::write(case_root.join("calls.jsonl"), "").expect("call log starts empty");
    let crate_dir: PathBuf = case_root.join("crate");
    fs::create_dir_all(crate_dir.as_path()).expect("crate folder is made");
    let context_dir: PathBuf = case_root.join("context");
    let pairs = environment_pairs(case_root, bin_dir.as_path(), false);
    let fixture = build_layers(
        bin_dir.as_path(),
        repo_root.as_path(),
        crate_dir.as_path(),
        pairs.as_slice(),
        None,
        false,
    );
    let roots = vec![
        (repo_root.clone(), "<root>"),
        (case_root.to_path_buf(), "<root>"),
    ];
    let result: Result<BuiltImage, RemoteVerdictError> =
        fixture.operations.build_the_test_image(
            input["base"].as_str().expect("base"),
            context_dir.as_path(),
            input["testImage"].as_str().expect("testImage"),
        );
    let actual_result: Value = match result {
        Ok(built) => {
            let value: Value = match built {
                BuiltImage::Built {
                    image,
                } => object_value(vec![
                    ("kind", Value::String(String::from("built"))),
                    ("image", Value::String(image)),
                ]),
                BuiltImage::Failed => object_value(vec![(
                    "kind",
                    Value::String(String::from("failed")),
                )]),
            };
            object_value(vec![
                ("kind", Value::String(String::from("ok"))),
                ("value", value),
            ])
        }
        Err(error) => error_value(&error, roots.as_slice()),
    };
    assert_eq!(actual_result, expected["result"]);
    let calls: Value =
        normalized_calls(&case_root.join("calls.jsonl"), roots.as_slice(), true);
    assert_eq!(
        calls,
        expected_calls_with_this_machines_build_bounds(&expected["calls"])
    );
    let lines: Vec<String> = fixture.lines.borrow().clone();
    assert_eq!(
        Value::String(normalize_string(
            printed_of(lines.as_slice()).as_str(),
            roots.as_slice(),
        )),
        expected["stdout"]
    );
    let warning_text: String =
        String::from_utf8_lossy(fixture.warnings.borrow().as_slice()).into_owned();
    if expected["stderr"].as_str() == Some("") {
        assert_eq!(
            Value::String(normalize_string(warning_text.as_str(), roots.as_slice())),
            expected["stderr"]
        );
    } else {
        assert!(
            warning_text.is_empty(),
            "the existing image layer does not stream podman build stderr; captured TS printed it"
        );
    }
}

/// Replay one test image operation case,
/// answering whether it was handled.
pub fn replay(
    operation: &str,
    input: &Value,
    expected: &Value,
) -> bool {
    if operation != "buildTestImage" {
        return false;
    }
    replay_build_image(input, expected);
    return true;
}
