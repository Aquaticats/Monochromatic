//! Sidecar tests for the captured Containerfile and layered-build fixtures.

use super::*;
use serde_json::Value;
use std::path::Path;
use std::path::PathBuf;

fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/container-image");
}

fn read_fixture(path: &str) -> Vec<u8> {
    let full_path: PathBuf = fixture_root().join(path);
    return std::fs::read(&full_path).expect("fixture file is readable");
}

fn read_fixture_text(path: &str) -> String {
    let full_path: PathBuf = fixture_root().join(path);
    return std::fs::read_to_string(&full_path).expect("fixture text is readable");
}

fn read_fixture_json(path: &str) -> Value {
    let bytes: Vec<u8> = read_fixture(path);
    return serde_json::from_slice(&bytes).expect("fixture file is valid JSON");
}

fn json_string_list(value: &Value) -> Vec<String> {
    let items: &Vec<Value> = value.as_array().expect("value is a list");
    let mut strings: Vec<String> = Vec::new();
    for item in items {
        strings.push(item.as_str().expect("list item is a string").to_string());
    }
    return strings;
}

#[test]
fn generated_test_containerfile_matches_both_committed_outputs() {
    let fixture: Value = read_fixture_json("containerfile/generated-containerfile-inputs.json");
    assert_eq!(
        fixture["host"]["imageRootDirectory"].as_str(),
        Some(IMAGE_ROOT_DIRECTORY)
    );
    assert_eq!(
        fixture["guest"]["imagePackageRoot"].as_str(),
        Some(IMAGE_PACKAGE_ROOT)
    );
    let constants: &Value = &fixture["constants"];
    assert_eq!(constants["subjectCrate"].as_str(), Some(SUBJECT_CRATE));
    // The recorded crates are handed in: the capture is a record, and the gate reads its own from the manifests.
    let path_crates: Vec<String> = json_string_list(&constants["pathCrates"]);
    let mut wrapper_crates: Vec<String> = vec![SUBJECT_CRATE.to_string()];
    wrapper_crates.extend(path_crates.iter().cloned());
    assert_eq!(
        json_string_list(&constants["wrapperCrates"]),
        wrapper_crates
    );
    let mut expected_run_arguments: Vec<String> = Vec::new();
    for argument in RUN_ARGUMENTS {
        expected_run_arguments.push(argument.to_string());
    }
    assert_eq!(
        json_string_list(&constants["runArguments"]),
        expected_run_arguments
    );
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        let input: &Value = &test_case["input"];
        let containerfile_input: TestContainerfileInput<'_> = TestContainerfileInput {
            base: input["base"].as_str().expect("base is a string"),
            jobs: input["jobs"].as_u64().expect("jobs is a number"),
            settings_file: input["settingsFile"]
                .as_str()
                .expect("settings file is a string"),
            path_crates: path_crates.as_slice(),
        };
        let generated: String = test_containerfile(&containerfile_input);
        let output_file: &str = test_case["outputFile"]
            .as_str()
            .expect("output file is a string");
        let expected_text: String = read_fixture_text(output_file);
        assert_eq!(generated, expected_text, "{name}");
        let expected_sha: &str = test_case["sha256"].as_str().expect("sha is a string");
        assert_eq!(
            crate::container_image_sha256::sha256_hex(generated.as_bytes()),
            expected_sha,
            "{name}"
        );
    }
}

#[test]
fn layered_build_lines_match_the_fixture_vectors() {
    let fixture: Value = read_fixture_json("containerfile/layered-build-vectors.json");
    assert_eq!(
        fixture["imageRootDirectory"].as_str(),
        Some(IMAGE_ROOT_DIRECTORY)
    );
    assert_eq!(
        fixture["imagePackageRoot"].as_str(),
        Some(IMAGE_PACKAGE_ROOT)
    );
    let prelude_cases: &Vec<Value> = fixture["builderPreludeLines"]
        .as_array()
        .expect("prelude cases are a list");
    for test_case in prelude_cases {
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        let environment: &str = test_case["input"]["environment"]
            .as_str()
            .expect("environment is a string");
        let expected: Vec<String> = json_string_list(&test_case["output"]);
        assert_eq!(builder_prelude_lines(environment), expected, "{name}");
    }
    let touched_cases: &Vec<Value> = fixture["touchedCargoRun"]
        .as_array()
        .expect("touched cases are a list");
    for test_case in touched_cases {
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        let input: &Value = &test_case["input"];
        let touched_paths: Vec<String> = json_string_list(&input["touchedPaths"]);
        let cargo_arguments: Vec<String> = json_string_list(&input["cargoArguments"]);
        let actual: String = touched_cargo_run(&touched_paths, &cargo_arguments);
        assert_eq!(
            actual,
            test_case["output"]
                .as_str()
                .expect("expected line is a string"),
            "{name}"
        );
    }
}

#[test]
fn a_crate_beside_the_wrapper_is_copied_whole_and_not_with_the_wrapper() {
    let path_crates: Vec<String> = vec![
        String::from("linter/first"),
        String::from("linter/second"),
        String::from("git-policy/helper"),
    ];
    assert_eq!(
        path_crate_roots(&path_crates),
        vec![String::from("linter"), String::from("git-policy/helper")]
    );
}
