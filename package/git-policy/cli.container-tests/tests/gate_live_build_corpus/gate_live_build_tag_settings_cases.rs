//! Replays the captured tag,
//! settings-file and replaced-image cleanup cases.

use std::fs;
use std::path::PathBuf;

use git_policy_cli_container_tests::container_image_settings_file::repository_settings_file_name_of;
use git_policy_cli_container_tests::gate_live_build_image_cleanup::{
    GateLiveBuildCleanup,
    remove_replaced_image_bounded,
};
use git_policy_cli_container_tests::gate_manifest_image_tag::{
    GATE_IMAGE_TAG_VARIABLE,
    NATIVE_TEST_IMAGE_REPOSITORY,
    gate_image_tag_of,
};
use git_policy_cli_container_tests::gate_scope_image_retention::{
    ImageName,
    image_names,
};
use git_policy_cli_container_tests::remote_prepare_gate_step::RENTED_GATE_STEP_DEADLINE_MILLISECONDS;
use serde_json::Value;

use crate::gate_live_build_fixture_support::{
    error_outcome,
    install_stand_in,
    json_object,
    json_text,
    normalize_paths,
    ok_outcome,
    printed_text,
    read_calls,
    read_fixture_json,
    scratch_case,
    string_list,
    string_map,
    write_responses,
};

#[test]
fn tag_fixture_cases_match() {
    let fixture: Value = read_fixture_json("tag.json");
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("tag cases are an array");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let environment = string_map(&case["environment"]);
        let tag: String =
            gate_image_tag_of(environment.get(GATE_IMAGE_TAG_VARIABLE).map(String::as_str))
                .to_owned();
        assert_eq!(
            Some(tag.as_str()),
            case["imageTag"].as_str(),
            "{name}: image tag"
        );
        let test_image: String = format!("{NATIVE_TEST_IMAGE_REPOSITORY}:{tag}");
        assert_eq!(
            Some(test_image.as_str()),
            case["testImage"].as_str(),
            "{name}: test image"
        );
    }
}

#[test]
fn settings_fixture_cases_match() {
    let fixture: Value = read_fixture_json("settings.json");
    let cases: &Vec<Value> = fixture["cases"]
        .as_array()
        .expect("settings cases are an array");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let scratch = scratch_case("settings-");
        let root: &std::path::Path = scratch.path();
        let existing: Vec<String> = string_list(&case["input"]["existingFiles"]);
        for file_name in existing {
            fs::write(root.join(file_name), "{}\n").expect("settings fixture file is written");
        }
        let actual: Value = match repository_settings_file_name_of(root) {
            Ok(found) => ok_outcome(json_text(found.as_str())),
            Err(error) => error_outcome("Error", error.to_string().as_str()),
        };
        assert_eq!(&actual, &case["outcome"], "{name}: settings outcome");
    }
}

fn after_images_template(input: &Value) -> Value {
    if let Some(failure) = input.get("afterImagesFailure") {
        return failure.clone();
    }
    let after_output: &str = input["afterOutput"].as_str().expect("afterOutput is text");
    let mut fields: Vec<(&str, Value)> = vec![
        ("status", Value::from(0)),
        ("stdout", json_text(after_output)),
        ("stderr", json_text("")),
    ];
    if input["afterImagesUnlink"].as_bool() == Some(true) {
        fields.push(("unlinkProgram", Value::Bool(true)));
    }
    return json_object(fields);
}

#[test]
fn replaced_image_fixture_cases_match() {
    let fixture: Value = read_fixture_json("replaced-image.json");
    let cases: &Vec<Value> = fixture["cases"]
        .as_array()
        .expect("replaced cases are an array");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let input: &Value = &case["input"];
        let scratch = scratch_case("replaced-");
        let case_directory: PathBuf = scratch.path().to_path_buf();
        let empty_path: bool = input["emptyPath"].as_bool().unwrap_or(false);
        let bin_directory: PathBuf = case_directory.join("fake-bin");
        if empty_path {
            fs::create_dir_all(case_directory.join("empty-bin")).expect("empty bin exists");
        } else {
            let _installed: PathBuf = install_stand_in(case_directory.as_path(), "podman");
        }
        let search_path: PathBuf = if empty_path {
            case_directory.join("empty-bin")
        } else {
            bin_directory
        };
        let mut command_environment: std::collections::BTreeMap<String, String> =
            std::collections::BTreeMap::new();
        command_environment.insert(
            String::from("PATH"),
            search_path.to_string_lossy().into_owned(),
        );
        let responses: Value = json_object(vec![
            (
                "podmanImages",
                Value::Array(vec![after_images_template(input)]),
            ),
            ("podmanRm", input["podmanRm"].clone()),
        ]);
        write_responses(case_directory.as_path(), &responses);
        let before: Vec<ImageName> = image_names(
            input["beforeOutput"]
                .as_str()
                .expect("beforeOutput is text"),
        );
        let name_text: &str = input["name"].as_str().expect("image name is text");
        let cleanup: GateLiveBuildCleanup<'_> = GateLiveBuildCleanup {
            podman_program: "podman",
            environment: Some(&command_environment),
            command_deadline_milliseconds: RENTED_GATE_STEP_DEADLINE_MILLISECONDS,
            before: before.as_slice(),
            name: name_text,
        };
        let mut printed: Vec<String> = Vec::new();
        let actual: Value = match remove_replaced_image_bounded(&cleanup, &mut printed) {
            Ok(()) => ok_outcome(json_object(vec![(
                "printed",
                json_text(printed_text(printed.as_slice()).as_str()),
            )])),
            Err(error) => error_outcome(error.name(), error.message().as_str()),
        };
        assert_eq!(&actual, &case["outcome"], "{name}: cleanup outcome");
        let replacements = vec![(
            case_directory.to_string_lossy().into_owned(),
            String::from("<WORK>"),
        )];
        let calls: Value = normalize_paths(
            &Value::Array(read_calls(case_directory.as_path())),
            &replacements,
        );
        assert_eq!(&calls, &case["calls"], "{name}: recorded cleanup calls");
    }
}
