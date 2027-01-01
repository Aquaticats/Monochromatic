//! Sidecar tests for the captured base-image fixtures.

use super::*;
use crate::container_image_base_image_constants::{
    BROWSERSLIST_DATA_DOWNLOAD_ARGUMENT,
    BROWSERSLIST_DATA_LOCK_ARGUMENT,
    END_TO_END_REPOSITORY,
    GATE_REPOSITORY,
    PODMAN_BUILD_TEMP_DIRECTORY,
    RUST_TOOLCHAIN_BUILD_ARGUMENT_NAME,
    browserslist_data_download_path,
    browserslist_data_lock_path,
    end_to_end_containerfile_path,
    gate_containerfile_path,
    repository_root,
};
use crate::container_image_base_image_names::{
    base_image_instructions,
    base_image_name_problem,
    containerfile_base_problem,
    holds_a_bare_image_id,
    is_a_bare_image_id,
    refuse_pinned_containerfile,
};
use serde_json::Value;
use std::path::PathBuf;

fn fixture_root() -> PathBuf {
    return std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/container-image");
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

fn tag_input_from_json(value: &Value) -> TestBaseTagInput<'_> {
    let repository: &str = value["repository"]
        .as_str()
        .expect("repository is a string");
    let cachyos_image_id: &str = value["cachyosImageId"]
        .as_str()
        .expect("image id is a string");
    let containerfile_text: &str = value["containerfileText"]
        .as_str()
        .expect("containerfile text is a string");
    let build_arguments_text: &str = match value.get("buildArgumentsText") {
        Some(field) => field.as_str().expect("build arguments text is a string"),
        None => "",
    };
    return TestBaseTagInput {
        repository,
        cachyos_image_id,
        containerfile_text,
        build_arguments_text,
    };
}

#[test]
fn fixture_index_digests_match_the_committed_files() {
    let index: Value = read_fixture_json("index.json");
    let fixtures: &Vec<Value> = index["fixtures"]
        .as_array()
        .expect("fixture list is present");
    for item in fixtures {
        let path_text: &str = item["path"].as_str().expect("fixture path is a string");
        let expected_sha: &str = item["sha256"].as_str().expect("digest is a string");
        let expected_bytes: u64 = item["bytes"].as_u64().expect("size is a number");
        let content: Vec<u8> = read_fixture(path_text);
        let actual_sha: String = crate::container_image_sha256::sha256_hex(&content);
        assert_eq!(actual_sha, expected_sha, "digest of {path_text}");
        assert_eq!(content.len() as u64, expected_bytes, "size of {path_text}");
    }
}

#[test]
fn host_constants_and_paths_match_the_fixture() {
    let fixture: Value = read_fixture_json("base/host-constants.json");
    assert_eq!(
        fixture["repositories"]["gateRepository"].as_str(),
        Some(GATE_REPOSITORY)
    );
    assert_eq!(
        fixture["repositories"]["endToEndRepository"].as_str(),
        Some(END_TO_END_REPOSITORY)
    );
    assert_eq!(
        fixture["buildArguments"]["browserslistDataLockArgument"].as_str(),
        Some(BROWSERSLIST_DATA_LOCK_ARGUMENT)
    );
    assert_eq!(
        fixture["buildArguments"]["browserslistDataDownloadArgument"].as_str(),
        Some(BROWSERSLIST_DATA_DOWNLOAD_ARGUMENT)
    );
    assert_eq!(
        fixture["buildArguments"]["rustToolchainArgument"].as_str(),
        Some(RUST_TOOLCHAIN_BUILD_ARGUMENT_NAME)
    );
    assert_eq!(
        fixture["hostBuildEnvironment"]["PODMAN_BUILD_TEMP_DIRECTORY"].as_str(),
        Some(PODMAN_BUILD_TEMP_DIRECTORY)
    );
    let root: PathBuf = repository_root();
    let root_text: String = root.to_string_lossy().into_owned();
    let relative_of = |path: PathBuf| -> String {
        let path_text: String = path.to_string_lossy().into_owned();
        let prefix: String = format!("{root_text}/");
        assert!(
            path_text.starts_with(&prefix),
            "path {path_text} is inside {root_text}"
        );
        return path_text[prefix.len()..].to_string();
    };
    let expected_paths: &Value = &fixture["hostPaths"];
    assert_eq!(
        relative_of(gate_containerfile_path()),
        expected_paths["gateContainerfilePath"]
            .as_str()
            .expect("gate Containerfile path is a string")
    );
    assert_eq!(
        relative_of(browserslist_data_lock_path()),
        expected_paths["browserslistDataLockPath"]
            .as_str()
            .expect("browserslist lock path is a string")
    );
    assert_eq!(
        relative_of(browserslist_data_download_path()),
        expected_paths["browserslistDataDownloadPath"]
            .as_str()
            .expect("browserslist download path is a string")
    );
    assert_eq!(
        relative_of(end_to_end_containerfile_path()),
        expected_paths["endToEndContainerfilePath"]
            .as_str()
            .expect("end-to-end Containerfile path is a string")
    );
}

#[test]
fn locked_rust_toolchain_reads_and_rejects_the_fixture_cases() {
    let fixture: Value = read_fixture_json("base/lock-toolchain.json");
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("cases are a list");
    let repository_lock_text = read_fixture_text("inputs/chromapm.lock.json.fixture");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        let text: String = match test_case["input"].get("text") {
            Some(field) => field.as_str().expect("lock text is a string").to_string(),
            None => {
                let digest =
                    crate::container_image_sha256::sha256_hex(repository_lock_text.as_bytes());
                assert_eq!(
                    test_case["input"]["sha256"], digest,
                    "captured lock for {name}"
                );
                repository_lock_text.clone()
            }
        };
        let outcome: &Value = &test_case["outcome"];
        let actual: Result<String, LockedRustToolchainError> =
            locked_rust_toolchain_from_text(&text);
        let expected_ok: bool = outcome["ok"].as_bool().expect("ok is a boolean");
        if expected_ok {
            let expected_value: &str = outcome["value"]
                .as_str()
                .expect("successful value is a string");
            let actual_value: String = match actual {
                Ok(value) => value,
                Err(error) => panic!("{name}: expected {expected_value}, got {error}"),
            };
            assert_eq!(actual_value, expected_value, "{name}");
        } else {
            let expected_name: &str = outcome["error"]["name"]
                .as_str()
                .expect("error name is a string");
            let expected_message: &str = outcome["error"]["message"]
                .as_str()
                .expect("error message is a string");
            let error: LockedRustToolchainError = match actual {
                Ok(value) => panic!("{name}: expected failure, got {value}"),
                Err(caught) => caught,
            };
            assert_eq!(error.name(), expected_name, "{name}");
            let actual_message: String = error.to_string();
            if expected_message.contains("<JSON.parse error>") {
                let prefix: &str = "chromapm.lock.json is not JSON: ";
                assert!(
                    actual_message.starts_with(prefix),
                    "{name}: {actual_message}"
                );
                let normalized: String = format!("{prefix}<JSON.parse error>");
                assert_eq!(normalized, expected_message, "{name}");
                assert!(
                    actual_message.len() > prefix.len(),
                    "{name}: parser detail is present"
                );
            } else {
                assert_eq!(actual_message, expected_message, "{name}");
            }
        }
    }
}

#[test]
fn test_base_tag_matches_the_fixture_vectors() {
    let fixture: Value = read_fixture_json("base/tag-vectors.json");
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("cases are a list");
    let repository_lock_text = read_fixture_text("inputs/chromapm.lock.json.fixture");
    let toolchain: String = locked_rust_toolchain_from_text(&repository_lock_text)
        .expect("the repository lock names a Rust toolchain");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        let expected_output: &str = test_case["output"]
            .as_str()
            .expect("expected tag is a string");
        let input_value: &Value = &test_case["input"];
        let actual_output: String = match input_value.get("inputFiles") {
            Some(_) => {
                let containerfile_text: String =
                    read_fixture_text("inputs/native-test-base.Containerfile");
                let lock_bytes: Vec<u8> = read_fixture("inputs/browserslist-data.lock.json");
                let download_bytes: Vec<u8> = read_fixture("inputs/browserslist-data-download.py");
                let files: &Value = &input_value["inputFiles"];
                for file_name in [
                    "containerfile",
                    "browserslistDataLock",
                    "browserslistDataDownload",
                ] {
                    let file_fixture: &Value = &files[file_name];
                    let file_path: &str = file_fixture["path"]
                        .as_str()
                        .expect("input path is a string");
                    let expected_sha: &str = file_fixture["sha256"]
                        .as_str()
                        .expect("input digest is a string");
                    let content: Vec<u8> = read_fixture(file_path);
                    assert_eq!(
                        crate::container_image_sha256::sha256_hex(&content),
                        expected_sha,
                        "input digest of {file_path}"
                    );
                }
                let lock_text: String =
                    String::from_utf8(lock_bytes).expect("browserslist lock is UTF-8");
                let download_text: String = String::from_utf8(download_bytes)
                    .expect("browserslist download program is UTF-8");
                let build_arguments_text: String = format!(
                    "{BROWSERSLIST_DATA_LOCK_ARGUMENT}={lock_text}\n{BROWSERSLIST_DATA_DOWNLOAD_ARGUMENT}={download_text}\n{RUST_TOOLCHAIN_BUILD_ARGUMENT_NAME}={toolchain}"
                );
                let repository: &str = input_value["repository"]
                    .as_str()
                    .expect("repository is a string");
                let cachyos_image_id: &str = input_value["cachyosImageId"]
                    .as_str()
                    .expect("image id is a string");
                let input: TestBaseTagInput<'_> = TestBaseTagInput {
                    repository,
                    cachyos_image_id,
                    containerfile_text: &containerfile_text,
                    build_arguments_text: &build_arguments_text,
                };
                test_base_tag(&input)
            }
            None => {
                let input: TestBaseTagInput<'_> = tag_input_from_json(input_value);
                test_base_tag(&input)
            }
        };
        assert_eq!(actual_output, expected_output, "{name}");
        if let Some(same_value) = test_case.get("sameOutputAs") {
            let same_input: TestBaseTagInput<'_> = tag_input_from_json(same_value);
            assert_eq!(test_base_tag(&same_input), expected_output, "{name}");
        }
        if let Some(equal_value) = test_case.get("equalsOutputOf") {
            let equal_input: TestBaseTagInput<'_> = tag_input_from_json(equal_value);
            assert_eq!(test_base_tag(&equal_input), expected_output, "{name}");
        }
        if let Some(different_value) = test_case.get("differentFrom") {
            let different_input: TestBaseTagInput<'_> = tag_input_from_json(different_value);
            assert_ne!(test_base_tag(&different_input), expected_output, "{name}");
        }
    }
}

#[test]
fn base_image_naming_rules_match_the_fixture_cases() {
    let fixture: Value = read_fixture_json("base/base-name-validation.json");
    let instructions: Vec<String> = base_image_instructions();
    let expected_instructions: &Vec<Value> = fixture["baseImageInstructions"]
        .as_array()
        .expect("base instructions are a list");
    assert_eq!(instructions.len(), expected_instructions.len());
    for (actual, expected) in instructions.iter().zip(expected_instructions.iter()) {
        assert_eq!(Some(actual.as_str()), expected.as_str());
    }
    let bare_cases: &Vec<Value> = fixture["bareImageIdCases"]
        .as_array()
        .expect("bare id cases are a list");
    for test_case in bare_cases {
        let op: &str = test_case["op"].as_str().expect("op is a string");
        let input: &str = test_case["input"].as_str().expect("input is a string");
        let expected: bool = test_case["output"].as_bool().expect("output is a boolean");
        let actual: bool = if op == "isABareImageId" {
            is_a_bare_image_id(input)
        } else {
            holds_a_bare_image_id(input)
        };
        assert_eq!(actual, expected, "{op} on {input}");
    }
    let name_cases: &Vec<Value> = fixture["baseImageNameProblem"]
        .as_array()
        .expect("name cases are a list");
    for test_case in name_cases {
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        let input: &str = test_case["input"].as_str().expect("input is a string");
        let outcome: &Value = &test_case["outcome"];
        match base_image_name_problem(input) {
            None => assert_eq!(outcome["accepted"].as_bool(), Some(true), "{name}"),
            Some(message) => {
                assert_eq!(outcome["accepted"].as_bool(), Some(false), "{name}");
                assert_eq!(
                    outcome["message"].as_str(),
                    Some(message.as_str()),
                    "{name}"
                );
            }
        }
    }
    let containerfile_cases: &Vec<Value> = fixture["containerfileBaseProblem"]
        .as_array()
        .expect("Containerfile cases are a list");
    for test_case in containerfile_cases {
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        let input: &Value = &test_case["input"];
        let containerfile: &str = input["containerfile"]
            .as_str()
            .expect("Containerfile name is a string");
        let text: String = match input.get("text") {
            Some(field) => field.as_str().expect("text is a string").to_string(),
            None => read_fixture_text(
                input["textSource"]
                    .as_str()
                    .expect("text source is a string"),
            ),
        };
        let outcome: &Value = &test_case["outcome"];
        match containerfile_base_problem(containerfile, &text) {
            None => assert_eq!(outcome["accepted"].as_bool(), Some(true), "{name}"),
            Some(message) => {
                assert_eq!(outcome["accepted"].as_bool(), Some(false), "{name}");
                assert_eq!(
                    outcome["message"].as_str(),
                    Some(message.as_str()),
                    "{name}"
                );
            }
        }
    }
    let refusal_cases: &Vec<Value> = fixture["refusePinnedContainerfile"]
        .as_array()
        .expect("refusal cases are a list");
    for test_case in refusal_cases {
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        let input: &Value = &test_case["input"];
        let containerfile: &str = input["containerfile"]
            .as_str()
            .expect("Containerfile name is a string");
        let text: &str = input["text"].as_str().expect("text is a string");
        let outcome: &Value = &test_case["outcome"];
        match refuse_pinned_containerfile(containerfile, text) {
            Ok(()) => assert_eq!(outcome["accepted"].as_bool(), Some(true), "{name}"),
            Err(error) => {
                assert_eq!(outcome["accepted"].as_bool(), Some(false), "{name}");
                assert_eq!(
                    Some(error.name()),
                    outcome["error"]["name"].as_str(),
                    "{name}"
                );
                assert_eq!(
                    error.to_string(),
                    outcome["error"]["message"]
                        .as_str()
                        .expect("error message is a string"),
                    "{name}"
                );
            }
        }
    }
}
