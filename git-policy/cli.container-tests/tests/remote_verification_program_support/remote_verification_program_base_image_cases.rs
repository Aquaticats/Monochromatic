//! Replay of the pulled base and derived base reference cases.

use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use git_policy_cli_container_tests::remote_prepare_gate_images_pull::PulledCachyos;
use git_policy_cli_container_tests::remote_verdict_error::RemoteVerdictError;
use git_policy_cli_container_tests::remote_verdict_program_operations::PulledBase;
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

/// Replay one pull the base case.
fn replay_pull_base(
    input: &Value,
    expected: &Value,
) {
    let scratch = scratch_dir("pull-base");
    let case_root: &Path = scratch.path();
    let repo_root: PathBuf = case_root.join("fixture-repo");
    prepare_fixture_repository(repo_root.as_path());
    let bin_dir: PathBuf = case_root.join("bin");
    link_stand_in(bin_dir.as_path(), "node");
    link_stand_in(bin_dir.as_path(), "podman");
    let resolver_stdout: String = input["resolverStdout"]
        .as_str()
        .expect("resolverStdout")
        .to_string();
    let pull: &Value = &input["pull"];
    let inspect: &Value = &input["inspect"];
    let scenario: Value = object_value(vec![
        (
            "node",
            Value::Array(vec![static_answer(0, resolver_stdout.as_str(), "")]),
        ),
        (
            "podman",
            Value::Array(vec![
                static_answer(
                    i32::try_from(pull["status"].as_i64().expect("pull status"))
                        .expect("pull status fits"),
                    pull["stdout"].as_str().unwrap_or(""),
                    pull["stderr"].as_str().unwrap_or(""),
                ),
                static_answer(
                    i32::try_from(inspect["status"].as_i64().expect("inspect status"))
                        .expect("inspect status fits"),
                    inspect["stdout"].as_str().unwrap_or(""),
                    inspect["stderr"].as_str().unwrap_or(""),
                ),
            ]),
        ),
    ]);
    write_scenario(&case_root.join("scenario.json"), &scenario);
    fs::write(case_root.join("calls.jsonl"), "").expect("call log starts empty");
    let crate_dir: PathBuf = case_root.join("crate");
    fs::create_dir_all(crate_dir.as_path()).expect("crate folder is made");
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
    let result: Result<PulledBase, RemoteVerdictError> = fixture.operations.pull_the_base();
    let actual_result: Value = match result {
        Ok(pulled) => {
            let record: PulledCachyos = fixture
                .operations
                .pulled_record()
                .expect("pull stored its record");
            assert_eq!(record.cachyos_image, pulled.cachyos_image);
            object_value(vec![
                ("kind", Value::String(String::from("ok"))),
                (
                    "value",
                    object_value(vec![
                        ("cachyosImage", Value::String(record.cachyos_image.clone())),
                        (
                            "cachyosImageId",
                            Value::String(record.cachyos_image_id.clone()),
                        ),
                    ]),
                ),
            ])
        }
        Err(error) => error_value(&error, roots.as_slice()),
    };
    assert_eq!(actual_result, expected["result"]);
    let calls: Value = normalized_calls(&case_root.join("calls.jsonl"), roots.as_slice(), false);
    assert_eq!(calls, expected["calls"]);
    let warning_text: String =
        String::from_utf8_lossy(fixture.warnings.borrow().as_slice()).into_owned();
    assert_eq!(
        Value::String(normalize_string(warning_text.as_str(), roots.as_slice())),
        expected["stderr"]
    );
    assert!(fixture.lines.borrow().is_empty());
    assert_eq!(expected["stdout"], "");
}

/// Build the podman answer sequence for an ensure base case.
fn ensure_podman_answers(input: &Value) -> Vec<Value> {
    let inspections: Vec<Value> = input["inspections"]
        .as_array()
        .expect("inspections")
        .clone();
    let mut answers: Vec<Value> = Vec::new();
    for (index, inspection) in inspections.iter().enumerate() {
        if index == 1 && input.get("buildStatus").is_some() {
            answers.push(static_answer(
                i32::try_from(input["buildStatus"].as_i64().expect("buildStatus"))
                    .expect("build status fits"),
                input["buildStdout"].as_str().unwrap_or(""),
                input["buildStderr"].as_str().unwrap_or(""),
            ));
        }
        answers.push(static_answer(
            i32::try_from(inspection["status"].as_i64().expect("inspection status"))
                .expect("inspection status fits"),
            inspection["stdout"].as_str().unwrap_or(""),
            inspection["stderr"].as_str().unwrap_or(""),
        ));
    }
    return answers;
}

/// Replay one ensure the base case.
fn replay_ensure_base(
    input: &Value,
    expected: &Value,
) {
    let scratch = scratch_dir("ensure-base");
    let case_root: &Path = scratch.path();
    let repo_root: PathBuf = case_root.join("fixture-repo");
    prepare_fixture_repository(repo_root.as_path());
    let bin_dir: PathBuf = case_root.join("bin");
    link_stand_in(bin_dir.as_path(), "podman");
    link_stand_in(bin_dir.as_path(), "node");
    let scenario: Value = object_value(vec![
        (
            "node",
            Value::Array(vec![static_answer(
                0,
                "pacman\n/usr/local/bin/pacman\n",
                "",
            )]),
        ),
        ("podman", Value::Array(ensure_podman_answers(input))),
    ]);
    write_scenario(&case_root.join("scenario.json"), &scenario);
    fs::write(case_root.join("calls.jsonl"), "").expect("call log starts empty");
    let crate_dir: PathBuf = case_root.join("crate");
    fs::create_dir_all(crate_dir.as_path()).expect("crate folder is made");
    let pairs = environment_pairs(case_root, bin_dir.as_path(), false);
    let fixture = build_layers(
        bin_dir.as_path(),
        repo_root.as_path(),
        crate_dir.as_path(),
        pairs.as_slice(),
        None,
        false,
    );
    let cachyos_image: String = input["pulled"]["cachyosImage"]
        .as_str()
        .expect("pulled image")
        .to_string();
    let cachyos_image_id: String = input["pulled"]["cachyosImageId"]
        .as_str()
        .expect("pulled id")
        .to_string();
    fixture.operations.remember_pulled(PulledCachyos {
        cachyos_image: cachyos_image.clone(),
        cachyos_image_id,
    });
    let roots = vec![
        (repo_root.clone(), "<root>"),
        (case_root.to_path_buf(), "<root>"),
    ];
    let result: Result<String, RemoteVerdictError> =
        fixture.operations.ensure_the_base(&PulledBase {
            cachyos_image,
        });
    let actual_result: Value = match result {
        Ok(base) => object_value(vec![
            ("kind", Value::String(String::from("ok"))),
            ("value", Value::String(base)),
        ]),
        Err(error) => error_value(&error, roots.as_slice()),
    };
    assert_eq!(actual_result, expected["result"]);
    let calls: Value = normalized_calls(&case_root.join("calls.jsonl"), roots.as_slice(), false);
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
    assert_eq!(
        Value::String(normalize_string(warning_text.as_str(), roots.as_slice())),
        expected["stderr"]
    );
}

/// Replay one base image operation case,
/// answering whether it was handled.
pub fn replay(
    operation: &str,
    input: &Value,
    expected: &Value,
) -> bool {
    match operation {
        "pullBase" => {
            replay_pull_base(input, expected);
            return true;
        }
        "ensureBase" => {
            replay_ensure_base(input, expected);
            return true;
        }
        _ => return false,
    }
}
