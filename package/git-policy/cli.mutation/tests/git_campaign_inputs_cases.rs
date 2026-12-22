//! What:
//!  Replay the captured Git campaign input cases against the Rust port and shared bindings.
//! Why:
//!  The gate image reader,
//!  the pass-one selection and the campaign command binding must match the captured TypeScript behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases) assert.deepEqual(run(testCase), testCase.expected);
//! ```

/// Import the gate image reader and its constants.
use git_policy_cli_mutation::git_campaign_inputs_gate_image_tag::{
    DEFAULT_GATE_IMAGE_TAG,
    GATE_IMAGE_TAG_VARIABLE,
    NATIVE_TEST_IMAGE_REPOSITORY,
    gate_image_of,
    gate_image_tag_of,
    launcher_image_arguments,
};
/// Import the campaign command request,
/// shared builder implementation and free binding.
use git_policy_cli_mutation::git_mutation_campaign_command::{
    GitMutationCampaignCommandBuilder,
    GitMutationCampaignCommandRequest,
    GitMutationSharedCampaignCommandBuilder,
    campaign_command as build_campaign_command,
};
/// Import the pass-one result,
/// error and shared binding under test.
use git_policy_cli_mutation::git_mutation_pass_one::{
    GitMutationPassOne,
    GitMutationPassOneError,
    SLOW_TEST_TARGETS,
    pass_one_for_with_shared_selection,
    select_tests_arguments,
};
/// Import the shared launcher option parser and its typed input record.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_launcher_options::LauncherParseInput;
/// Import the shared launcher option parser entry point.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_options::parse_launcher_options;
/// Import the parsed JSON value type.
use serde_json::Value;
/// Import the sorted environment map.
use std::collections::BTreeMap;
/// Import filesystem calls for the fixture crate copy.
use std::fs;
/// Import path types for the fixture crate materialization.
use std::path::PathBuf;
/// Import the disposable directory builder.
use tempfile::{
    Builder,
    TempDir,
};

/// Read a required string field from a fixture JSON object.
fn fixture_text<'text>(
    object: &'text Value,
    key: &str,
) -> &'text str {
    return object
        .get(key)
        .and_then(Value::as_str)
        .expect("fixture text field exists");
}

/// Read an array of strings from a fixture JSON value.
fn fixture_strings(value: &Value) -> Vec<String> {
    return value
        .as_array()
        .expect("fixture string array exists")
        .iter()
        .map(|item| return String::from(item.as_str().expect("fixture array item is text")))
        .collect();
}

/// Read a fixture environment object into a sorted map.
fn fixture_environment(value: &Value) -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    let entries = value.as_object().expect("fixture environment is an object");
    for (name, entry) in entries {
        environment.insert(
            String::from(name.as_str()),
            String::from(entry.as_str().expect("fixture environment value is text")),
        );
    }
    return environment;
}

/// Compare a tooling rejection against its captured name and message.
fn assert_tooling_rejection(
    id: &str,
    name: &str,
    message: &str,
    expected: &Value,
) {
    assert_eq!(
        name,
        fixture_text(expected, "name"),
        "{id}: error name differs"
    );
    assert_eq!(
        message,
        fixture_text(expected, "message"),
        "{id}: error message differs"
    );
}

/// Copy the committed sample crate into one disposable folder,
/// removing the `.fixture` suffix from each file.
fn materialize_fixture_crate() -> TempDir {
    let package_root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let parent: PathBuf = package_root
        .join("target")
        .join("git-campaign-inputs-test-fixtures");
    fs::create_dir_all(parent.as_path()).expect("the fixture parent folder is created");
    let folder: TempDir = Builder::new()
        .prefix("git-campaign-inputs-work-")
        .tempdir_in(parent.as_path())
        .expect("the disposable wrapper folder is created");
    let source_root: PathBuf = package_root
        .join("fixtures")
        .join("git-campaign-inputs")
        .join("fixture-crate");
    let target_root: PathBuf = folder.path().join("fixture-crate");
    let mut pending: Vec<(PathBuf, PathBuf)> = vec![(source_root, target_root)];
    while let Some((source_folder, target_folder)) = pending.pop() {
        fs::create_dir_all(target_folder.as_path()).expect("the fixture folder is created");
        for directory_entry in
            fs::read_dir(source_folder.as_path()).expect("the fixture folder is read")
        {
            let entry = directory_entry.expect("the fixture entry is read");
            let source_path: PathBuf = entry.path();
            let file_name = entry.file_name();
            if source_path.is_dir() {
                pending.push((source_path, target_folder.join(file_name)));
                continue;
            }
            let name: &str = file_name.to_str().expect("the fixture file name is UTF-8");
            let target_name: String = match name.strip_suffix(".fixture") {
                Some(stripped) => String::from(stripped),
                None => String::from(name),
            };
            fs::copy(source_path.as_path(), target_folder.join(target_name))
                .expect("the fixture file is copied");
        }
    }
    return folder;
}

/// Replay every captured gate image tag case.
#[test]
fn git_campaign_inputs_gate_image_tag_cases_match_the_typescript_capture() {
    let fixture: Value = serde_json::from_str(include_str!(
        "../fixtures/git-campaign-inputs/gate-image-tag.json"
    ))
    .expect("the gate image fixture is JSON");
    let constants: &Value = &fixture["constants"];
    assert_eq!(
        NATIVE_TEST_IMAGE_REPOSITORY,
        fixture_text(constants, "nativeTestImageRepository")
    );
    assert_eq!(
        GATE_IMAGE_TAG_VARIABLE,
        fixture_text(constants, "gateImageTagVariable")
    );
    assert_eq!(
        DEFAULT_GATE_IMAGE_TAG,
        fixture_text(constants, "defaultGateImageTag")
    );
    let cases: &Vec<Value> = fixture
        .get("cases")
        .and_then(Value::as_array)
        .expect("the gate image fixture holds cases");
    for test_case in cases {
        let id: &str = fixture_text(test_case, "id");
        let group: &str = fixture_text(test_case, "group");
        let environment: BTreeMap<String, String> = fixture_environment(&test_case["environment"]);
        let expected: &Value = &test_case["expected"];
        match group {
            "gateImageTagOf" => {
                let expected_tag: &str = expected.as_str().expect("captured tag is text");
                assert_eq!(
                    gate_image_tag_of(&environment),
                    expected_tag,
                    "{id}: gate image tag differs"
                );
                let gate_image = gate_image_of(&environment);
                assert_eq!(gate_image.repository, NATIVE_TEST_IMAGE_REPOSITORY);
                assert_eq!(
                    gate_image.from_tag, expected_tag,
                    "{id}: gate image record differs"
                );
            }
            "launcherImageArguments" => {
                let expected_arguments: Vec<String> = fixture_strings(expected);
                assert_eq!(
                    launcher_image_arguments(&environment),
                    expected_arguments,
                    "{id}: launcher arguments differ"
                );
            }
            "parseLauncherOptions" => {
                let mut argv: Vec<String> = vec![
                    String::from("--task"),
                    String::from("//package/git-policy/cli:native:mutation:scoped"),
                    String::from("--tag-env"),
                    String::from(GATE_IMAGE_TAG_VARIABLE),
                ];
                argv.extend(launcher_image_arguments(&environment));
                argv.extend(fixture_strings(&test_case["extraArgs"]));
                let parse_environment: BTreeMap<String, String> = BTreeMap::new();
                let parse_input: LauncherParseInput<'_> = LauncherParseInput {
                    argv: argv.as_slice(),
                    environment: &parse_environment,
                    home: "/h",
                    package_directory: "/repo/package/mutation-test/cli-cargo-mutants",
                    working_directory: "/work",
                };
                let options = parse_launcher_options(&parse_input)
                    .expect("the captured launcher arguments parse");
                assert_eq!(
                    options.image_repository,
                    fixture_text(expected, "imageRepository"),
                    "{id}: parsed image repository differs"
                );
                assert_eq!(
                    options.from_tag.as_deref(),
                    Some(fixture_text(expected, "fromTag")),
                    "{id}: parsed from tag differs"
                );
            }
            _ => panic!("{id}: unknown gate image case group {group}"),
        }
    }
}

/// Replay every captured pass-one and shared selection case.
#[test]
fn git_campaign_inputs_pass_one_cases_match_the_typescript_capture() {
    let fixture: Value = serde_json::from_str(include_str!(
        "../fixtures/git-campaign-inputs/pass-one.json"
    ))
    .expect("the pass-one fixture is JSON");
    let constants: &Value = &fixture["constants"];
    assert_eq!(
        serde_json::to_value(SLOW_TEST_TARGETS).expect("slow targets serialize to JSON"),
        constants["slowTestTargets"],
        "slow test targets differ"
    );
    let crate_folder: TempDir = materialize_fixture_crate();
    let crate_directory: String = crate_folder
        .path()
        .join("fixture-crate")
        .to_string_lossy()
        .into_owned();
    let cases: &Vec<Value> = fixture
        .get("cases")
        .and_then(Value::as_array)
        .expect("the pass-one fixture holds cases");
    for test_case in cases {
        let id: &str = fixture_text(test_case, "id");
        let operation: &str = fixture_text(test_case, "operation");
        let input: &Value = &test_case["input"];
        let expected: &Value = &test_case["expected"];
        match operation {
            "passOneFor" => {
                let scopes: Vec<String> = fixture_strings(&input["scopes"]);
                let command: Vec<String> = fixture_strings(&input["command"]);
                if expected["ok"].as_bool() == Some(true) {
                    let actual: GitMutationPassOne = pass_one_for_with_shared_selection(
                        crate_directory.as_str(),
                        scopes.as_slice(),
                        command.as_slice(),
                    )
                    .expect("an accepted pass-one case succeeds");
                    let actual_value: Value =
                        serde_json::to_value(actual).expect("pass one serializes to JSON");
                    assert_eq!(&actual_value, &expected["value"], "{id}: pass one differs");
                } else {
                    let error: GitMutationPassOneError = pass_one_for_with_shared_selection(
                        crate_directory.as_str(),
                        scopes.as_slice(),
                        command.as_slice(),
                    )
                    .expect_err("a rejected pass-one case fails");
                    assert_tooling_rejection(
                        id,
                        error.name(),
                        error.to_string().as_str(),
                        expected,
                    );
                }
            }
            "selectTestsArguments" => {
                let command: Vec<String> = fixture_strings(&input["command"]);
                let filterset: &str = fixture_text(input, "filterset");
                match select_tests_arguments(command.as_slice(), filterset) {
                    Ok(selected_command) => {
                        assert_eq!(
                            expected["ok"].as_bool(),
                            Some(true),
                            "{id}: expected rejection came back accepted"
                        );
                        let actual_value: Value = serde_json::to_value(selected_command)
                            .expect("selected command serializes to JSON");
                        assert_eq!(
                            &actual_value, &expected["value"],
                            "{id}: selected command differs"
                        );
                    }
                    Err(error) => {
                        assert_eq!(
                            expected["ok"].as_bool(),
                            Some(false),
                            "{id}: expected acceptance came back rejected: {}",
                            error.message()
                        );
                        assert_tooling_rejection(id, error.name(), error.message(), expected);
                    }
                }
            }
            _ => panic!("{id}: unknown pass-one operation {operation}"),
        }
    }
}

/// Replay every captured campaign command binding case.
#[test]
fn git_campaign_inputs_campaign_command_cases_match_the_typescript_capture() {
    let fixture: Value = serde_json::from_str(include_str!(
        "../fixtures/git-campaign-inputs/campaign-command.json"
    ))
    .expect("the campaign command fixture is JSON");
    let cases: &Vec<Value> = fixture
        .get("cases")
        .and_then(Value::as_array)
        .expect("the campaign command fixture holds cases");
    for test_case in cases {
        let id: &str = fixture_text(test_case, "id");
        let input: &Value = &test_case["input"];
        let request: GitMutationCampaignCommandRequest = GitMutationCampaignCommandRequest {
            output_directory: String::from(fixture_text(input, "outputDirectory")),
            timeout_seconds: input["timeoutSeconds"]
                .as_u64()
                .expect("fixture test timeout is a number"),
            build_timeout_seconds: input["buildTimeoutSeconds"]
                .as_u64()
                .expect("fixture build timeout is a number"),
            additional_exclusions: fixture_strings(&input["additionalExclusions"]),
            tail: fixture_strings(&input["tail"]),
        };
        let expected: Vec<String> = fixture_strings(&test_case["expected"]);
        let actual: Vec<String> = build_campaign_command(&request);
        assert_eq!(actual, expected, "{id}: campaign command differs");
        let builder: GitMutationSharedCampaignCommandBuilder =
            GitMutationSharedCampaignCommandBuilder;
        let built: Vec<String> = builder.campaign_command(&request);
        assert_eq!(built, expected, "{id}: shared builder command differs");
    }
}
