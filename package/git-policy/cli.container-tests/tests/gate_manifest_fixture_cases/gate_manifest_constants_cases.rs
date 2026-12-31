use std::collections::BTreeMap;

use crate::gate_manifest_fixture_support::cases;
use crate::gate_manifest_fixture_support::object_value;
use crate::gate_manifest_fixture_support::read_fixture;
use git_policy_cli_container_tests::gate_manifest_evidence_directory::GATE_EVIDENCE_LINE_PREFIX;
use git_policy_cli_container_tests::gate_manifest_evidence_directory::GATE_PEAK_ROLES;
use git_policy_cli_container_tests::gate_manifest_fixture_root::GATE_FIXTURE_ROOT_MODE;
use git_policy_cli_container_tests::gate_manifest_fixture_root::GATE_FIXTURE_ROOT_SIZE;
use git_policy_cli_container_tests::gate_manifest_fixture_root::GATE_FIXTURE_ROOT_VARIABLE;
use git_policy_cli_container_tests::gate_manifest_fixture_root::fixture_root_arguments;
use git_policy_cli_container_tests::gate_manifest_fixture_root::gate_fixture_root;
use git_policy_cli_container_tests::gate_manifest_fixture_root::gate_fixture_root_mount_options;
use git_policy_cli_container_tests::gate_manifest_image_tag::DEFAULT_GATE_IMAGE_TAG;
use git_policy_cli_container_tests::gate_manifest_image_tag::GATE_IMAGE_TAG_VARIABLE;
use git_policy_cli_container_tests::gate_manifest_image_tag::NATIVE_TEST_IMAGE_REPOSITORY;
use git_policy_cli_container_tests::gate_manifest_image_tag::gate_image_tag_of;
use git_policy_cli_container_tests::gate_manifest_image_tag::launcher_image_arguments;
use git_policy_cli_container_tests::gate_manifest_paths::CHECKOUT_MARKER_NAME;
use git_policy_cli_container_tests::gate_manifest_paths::DEFAULT_GATE_WORKTREE_NAME;
use git_policy_cli_container_tests::gate_manifest_paths::GATE_LOG_FOLDER_SEGMENTS;
use git_policy_cli_container_tests::gate_manifest_paths::GATE_WORKTREE_ENVIRONMENT_VARIABLE;
use git_policy_cli_container_tests::gate_manifest_paths::GATE_WORKTREES_FOLDER_SEGMENTS;
use git_policy_cli_container_tests::gate_manifest_paths::GIT_DEADLINE_MILLISECONDS;
use git_policy_cli_container_tests::gate_manifest_paths::GIT_PROGRAM;
use git_policy_cli_container_tests::gate_manifest_paths::LOG_DIRECTORY_ENVIRONMENT_VARIABLE;
use git_policy_cli_container_tests::gate_manifest_paths::PROMPTLESS_GIT_SETTINGS;
use git_policy_cli_container_tests::gate_manifest_paths::REPOSITORY_ENVIRONMENT_VARIABLE;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_launcher_options::LauncherOptions;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_launcher_options::LauncherParseInput;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_options::parse_launcher_options;
use serde_json::Value;

fn strings_value(words: &[String]) -> Value {
    return Value::Array(
        words
            .iter()
            .map(|word| return Value::String(word.clone()))
            .collect(),
    );
}

fn environment_of(value: &Value) -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    if let Some(object) = value.as_object() {
        for (key, item) in object.iter() {
            environment.insert(
                key.clone(),
                item.as_str()
                    .expect("environment value is text")
                    .to_string(),
            );
        }
    }
    return environment;
}

#[test]
fn gate_manifest_constants_match_captured_values() {
    let fixture: Value = read_fixture("constants.json");
    let values = &fixture["values"];
    assert_eq!(
        Value::String(GATE_EVIDENCE_LINE_PREFIX.to_string()),
        values["gateEvidenceLinePrefix"]
    );
    let roles: Vec<Value> = GATE_PEAK_ROLES
        .iter()
        .map(|role| return Value::String(role.as_str().to_string()))
        .collect();
    assert_eq!(Value::Array(roles), values["gatePeakRoles"]);
    assert_eq!(
        Value::String(gate_fixture_root()),
        values["gateFixtureRoot"]
    );
    assert_eq!(
        Value::String(GATE_FIXTURE_ROOT_SIZE.to_string()),
        values["gateFixtureRootSize"]
    );
    assert_eq!(
        Value::String(GATE_FIXTURE_ROOT_MODE.to_string()),
        values["gateFixtureRootMode"]
    );
    assert_eq!(
        Value::String(gate_fixture_root_mount_options()),
        values["gateFixtureRootMountOptions"]
    );
    assert_eq!(
        Value::String(GATE_FIXTURE_ROOT_VARIABLE.to_string()),
        values["gateFixtureRootVariable"]
    );
    assert_eq!(
        Value::String(NATIVE_TEST_IMAGE_REPOSITORY.to_string()),
        values["nativeTestImageRepository"]
    );
    assert_eq!(
        Value::String(GATE_IMAGE_TAG_VARIABLE.to_string()),
        values["gateImageTagVariable"]
    );
    assert_eq!(
        Value::String(DEFAULT_GATE_IMAGE_TAG.to_string()),
        values["defaultGateImageTag"]
    );
    assert_eq!(
        Value::Number(serde_json::Number::from(GIT_DEADLINE_MILLISECONDS)),
        values["gitDeadlineMilliseconds"]
    );
    assert_eq!(Value::String(GIT_PROGRAM.to_string()), values["gitProgram"]);
    let mut settings = serde_json::Map::new();
    for (key, value) in PROMPTLESS_GIT_SETTINGS {
        settings.insert(key.to_string(), Value::String(value.to_string()));
    }
    assert_eq!(Value::Object(settings), values["promptlessGitSettings"]);
    let worktrees: Vec<Value> = GATE_WORKTREES_FOLDER_SEGMENTS
        .iter()
        .map(|part| return Value::String(part.to_string()))
        .collect();
    assert_eq!(
        Value::Array(worktrees),
        values["gateWorktreesFolderSegments"]
    );
    assert_eq!(
        Value::String(DEFAULT_GATE_WORKTREE_NAME.to_string()),
        values["defaultGateWorktreeName"]
    );
    let log_segments: Vec<Value> = GATE_LOG_FOLDER_SEGMENTS
        .iter()
        .map(|part| return Value::String(part.to_string()))
        .collect();
    assert_eq!(Value::Array(log_segments), values["gateLogFolderSegments"]);
    assert_eq!(
        Value::String(REPOSITORY_ENVIRONMENT_VARIABLE.to_string()),
        values["repositoryEnvironmentVariable"]
    );
    assert_eq!(
        Value::String(LOG_DIRECTORY_ENVIRONMENT_VARIABLE.to_string()),
        values["logDirectoryEnvironmentVariable"]
    );
    assert_eq!(
        Value::String(GATE_WORKTREE_ENVIRONMENT_VARIABLE.to_string()),
        values["gateWorktreeEnvironmentVariable"]
    );
    assert_eq!(
        Value::String(CHECKOUT_MARKER_NAME.to_string()),
        values["checkoutMarkerName"]
    );
}

#[test]
fn gate_manifest_fixture_root_arguments_match_captured_case() {
    let fixture: Value = read_fixture("fixture-root.json");
    let expected: &Value = &cases(&fixture)[0]["expected"];
    assert_eq!(strings_value(&fixture_root_arguments()), *expected);
}

#[test]
fn gate_manifest_image_tag_cases_match_captured_output() {
    let fixture: Value = read_fixture("image-tag.json");
    for case in cases(&fixture) {
        let name: &str = case["name"].as_str().expect("case name is text");
        let operation: &str = case["operation"].as_str().expect("operation is text");
        let environment = environment_of(&case["input"]["environment"]);
        if operation == "gate-image-tag-of" {
            assert_eq!(
                Value::String(
                    gate_image_tag_of(environment.get(GATE_IMAGE_TAG_VARIABLE).map(String::as_str))
                        .to_owned(),
                ),
                case["expected"],
                "case {name}"
            );
            continue;
        }
        let arguments = launcher_image_arguments(&environment);
        assert_eq!(
            strings_value(&arguments),
            case["expected"]["arguments"],
            "case {name} arguments"
        );
        let mut argv: Vec<String> = vec![
            "--task".to_string(),
            "//package/git-policy/cli:native:mutation:scoped".to_string(),
            "--tag-env".to_string(),
            GATE_IMAGE_TAG_VARIABLE.to_string(),
        ];
        argv.extend(arguments);
        if let Some(person) = case["input"]["personArguments"].as_array() {
            for item in person {
                argv.push(item.as_str().expect("person argument is text").to_string());
            }
        } else {
            argv.push("w5".to_string());
            argv.push("a.rs".to_string());
        }
        let parsed_environment: BTreeMap<String, String> = BTreeMap::new();
        let input = LauncherParseInput {
            argv: argv.as_slice(),
            environment: &parsed_environment,
            home: "/h",
            package_directory: "/repo/package/mutation-test/cli-cargo-mutants",
            working_directory: "/repo",
        };
        let options: LauncherOptions =
            parse_launcher_options(&input).expect("launcher arguments parse");
        let from_tag: Value = match options.from_tag.clone() {
            Some(tag) => Value::String(tag),
            None => Value::Null,
        };
        let parsed = object_value(vec![
            (
                "imageRepository",
                Value::String(options.image_repository.clone()),
            ),
            ("fromTag", from_tag),
        ]);
        assert_eq!(parsed, case["expected"]["parsed"], "case {name} parsed");
    }
}
