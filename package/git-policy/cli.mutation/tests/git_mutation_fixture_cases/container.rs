//! What:
//!  Replay the captured container campaign preparation cases against the Rust module.
//! Why:
//!  The command tail,
//!  pass-one selection,
//!  evidence root,
//!  limits and manifest shape must match the TypeScript source.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases) assert.deepEqual(await capture(testCase.input), testCase.expected);
//! ```

/// Import the shared fixture field readers and rejection comparison.
use crate::support::{
    assert_json_equal,
    assert_tooling_rejection,
    environment_of,
    materialize_fixture_crate,
    strings,
    text,
};
/// Import the campaign command builder integration point and request.
use git_policy_cli_mutation::git_mutation_campaign_command::{
    GitMutationCampaignCommandBuilder,
    GitMutationCampaignCommandRequest,
    campaign_command as shared_campaign_command,
};
/// Import the manifest header.
use git_policy_cli_mutation::git_mutation_campaign_manifest::GitMutationCampaignManifestHeader;
/// Import the campaign preparation under test.
use git_policy_cli_mutation::git_mutation_container_campaign::{
    CONTAINER_REPORT_DIRECTORY,
    GitMutationCampaignInput,
    prepare_container_campaign,
};
/// Import the gate image input record.
use git_policy_cli_mutation::git_mutation_gate_image_arguments::GitMutationGateImage;
/// Import the pass-one selector integration point.
use git_policy_cli_mutation::git_mutation_pass_one::{
    GitMutationSelectTestsArguments,
    select_tests_arguments as shared_select_tests_arguments,
};
/// Import the shared mutation tooling error type.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_error::CargoMutantsToolingError;
/// Import the parsed JSON value type.
use serde_json::Value;
/// Import the cell holding the recorded request.
use std::cell::RefCell;

/// Command builder that checks the captured request and returns the captured command.
struct CapturedCommandBuilder<'text> {
    /// Command the shared builder returned in TypeScript.
    command_result: Vec<String>,
    /// Timeout the captured request carried.
    expected_timeout_seconds: u64,
    /// Build timeout the captured request carried.
    expected_build_timeout_seconds: u64,
    /// Tail the captured command carried.
    expected_tail: &'text [String],
    /// Request this builder received.
    recorded: RefCell<Option<GitMutationCampaignCommandRequest>>,
}

/// Check the request fields and return the captured command.
impl GitMutationCampaignCommandBuilder for CapturedCommandBuilder<'_> {
    /// Compare the request with the captured values,
    /// record it and return the captured command.
    fn campaign_command(
        &self,
        request: &GitMutationCampaignCommandRequest,
    ) -> Vec<String> {
        assert_eq!(request.output_directory, CONTAINER_REPORT_DIRECTORY);
        assert!(
            request.additional_exclusions.is_empty(),
            "the native wrapper adds no product exclusions"
        );
        assert_eq!(request.timeout_seconds, self.expected_timeout_seconds);
        assert_eq!(
            request.build_timeout_seconds,
            self.expected_build_timeout_seconds
        );
        assert_eq!(request.tail, self.expected_tail);
        let actual_command: Vec<String> = shared_campaign_command(request);
        assert_eq!(
            actual_command, self.command_result,
            "the shared builder matches the captured command"
        );
        *self.recorded.borrow_mut() = Some(request.clone());
        return actual_command;
    }
}

/// Command builder that returns a fixed placeholder for rejected cases.
struct PlaceholderCommandBuilder;

/// Return a placeholder command for cases that fail before or during pass one.
impl GitMutationCampaignCommandBuilder for PlaceholderCommandBuilder {
    /// Answer a fixed placeholder command.
    fn campaign_command(
        &self,
        _request: &GitMutationCampaignCommandRequest,
    ) -> Vec<String> {
        return vec![String::from("cargo"), String::from("mutants")];
    }
}

/// Selector that checks the request and returns the captured pass-one command.
struct ExpectedSelector<'text> {
    /// Campaign command the pass-one function must hand to the selector.
    expected_command: &'text [String],
    /// Filterset the pass-one function must hand to the selector.
    expected_filterset: &'text str,
    /// Pass-one command the selector returns.
    command_result: Vec<String>,
}

/// Check the selector's inputs and return the captured pass-one command.
impl GitMutationSelectTestsArguments for ExpectedSelector<'_> {
    /// Check the command and filterset,
    /// then answer the captured pass-one command.
    fn select_tests_arguments(
        &self,
        command: &[String],
        filterset: &str,
    ) -> Result<Vec<String>, CargoMutantsToolingError> {
        assert_eq!(command, self.expected_command);
        assert_eq!(filterset, self.expected_filterset);
        let selected_command: Vec<String> = shared_select_tests_arguments(command, filterset)
            .expect("the shared selector accepts the captured filterset");
        assert_eq!(
            selected_command, self.command_result,
            "the shared selector matches the captured pass-one command"
        );
        return Ok(selected_command);
    }
}

/// Selector that reports an unexpected call.
struct UncalledSelector;

/// Refuse selection when a case must not reach pass one or already fails.
impl GitMutationSelectTestsArguments for UncalledSelector {
    /// Report that an unexpected selector call happened.
    fn select_tests_arguments(
        &self,
        _command: &[String],
        _filterset: &str,
    ) -> Result<Vec<String>, CargoMutantsToolingError> {
        return Err(CargoMutantsToolingError::new("selector must not run"));
    }
}

/// Find the captured command tail starting at the test-only feature arguments.
fn captured_command_tail(command: &[String]) -> Vec<String> {
    let marker: usize = command
        .iter()
        .position(|argument| return argument == "--cargo-arg=--features")
        .expect("the captured command holds the feature tail");
    return command[marker..].to_vec();
}

/// Replay every captured container campaign preparation case.
#[test]
fn git_mutation_container_cases_match_the_typescript_capture() {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../fixtures/git-mutation-options/container.json"
    ))
    .expect("the container fixture is JSON");
    let gate_image_fixture: &Value = &fixture["gateImage"];
    let repository: &str = text(gate_image_fixture, "repository");
    let default_tag: &str = text(gate_image_fixture, "defaultTag");
    let crate_folder = materialize_fixture_crate();
    let working_directory: String = crate_folder.path().to_string_lossy().into_owned();
    let cases: &Vec<Value> = fixture
        .get("cases")
        .and_then(Value::as_array)
        .expect("the container fixture holds cases");
    for test_case in cases {
        let id: &str = text(test_case, "id");
        let input_fixture: &Value = &test_case["input"];
        let argv: Vec<String> = strings(&input_fixture["args"]);
        let environment = environment_of(&input_fixture["environment"]);
        let from_tag: String = match environment.get("GIT_POLICY_NATIVE_IMAGE_TAG") {
            Some(value) => value.clone(),
            None => String::from(default_tag),
        };
        let gate_image: GitMutationGateImage<'_> = GitMutationGateImage {
            repository,
            from_tag: from_tag.as_str(),
        };
        let input: GitMutationCampaignInput<'_> = GitMutationCampaignInput {
            argv: argv.as_slice(),
            environment: &environment,
            working_directory: working_directory.as_str(),
            bin_directory: "/repo/package/git-policy/cli/bin",
            gate_image: &gate_image,
        };
        let expected: &Value = &test_case["expected"];
        if expected["ok"].as_bool() != Some(true) {
            let error =
                prepare_container_campaign(&input, &UncalledSelector, &PlaceholderCommandBuilder)
                    .expect_err("a rejected container case fails");
            assert_tooling_rejection(
                id,
                error.name(),
                error.to_string().as_str(),
                &expected["error"],
            );
            continue;
        }
        let expected_value: &Value = &expected["value"];
        let expected_command: Vec<String> = strings(&expected_value["command"]);
        let expected_tail: Vec<String> = captured_command_tail(expected_command.as_slice());
        let expected_limits: &Value = &expected_value["manifest"]["limits"];
        let builder: CapturedCommandBuilder<'_> = CapturedCommandBuilder {
            command_result: expected_command.clone(),
            expected_timeout_seconds: expected_limits["testTimeoutSeconds"]
                .as_u64()
                .expect("manifest test timeout is a number"),
            expected_build_timeout_seconds: expected_limits["buildTimeoutSeconds"]
                .as_u64()
                .expect("manifest build timeout is a number"),
            expected_tail: expected_tail.as_slice(),
            recorded: RefCell::new(None),
        };
        let expected_pass_one: &Value = &expected_value["passOne"];
        let selector: ExpectedSelector<'_> = if expected_pass_one.is_null() {
            ExpectedSelector {
                expected_command: expected_command.as_slice(),
                expected_filterset: "",
                command_result: expected_command.clone(),
            }
        } else {
            ExpectedSelector {
                expected_command: expected_command.as_slice(),
                expected_filterset: text(&expected_value["manifest"]["passOne"], "filterset"),
                command_result: strings(&expected_pass_one["command"]),
            }
        };
        // What: A one-pass case must not call the selector,
        //  so its result is discarded before comparison.
        let preparation = if expected_pass_one.is_null() {
            prepare_container_campaign(&input, &UncalledSelector, &builder)
                .expect("an accepted case prepares")
        } else {
            prepare_container_campaign(&input, &selector, &builder)
                .expect("an accepted two-pass case prepares")
        };
        assert_eq!(
            builder.recorded.borrow().as_ref(),
            Some(&preparation.command_request),
            "{id}: the builder received the stored request"
        );
        assert_eq!(preparation.test_image, text(expected_value, "testImage"));
        assert_eq!(
            preparation.mutation_image,
            text(expected_value, "mutationImage")
        );
        assert_eq!(
            preparation.test_image_hint,
            text(expected_value, "testImageHint")
        );
        assert_eq!(
            preparation.context_prefix,
            text(expected_value, "contextPrefix")
        );
        let normalized_evidence: String = preparation
            .evidence_root
            .replace(working_directory.as_str(), "/work");
        assert_eq!(
            normalized_evidence,
            text(expected_value, "evidenceRoot"),
            "{id}: evidence root differs"
        );
        assert_eq!(
            preparation.evidence_prefix,
            text(expected_value, "evidencePrefix")
        );
        assert_json_equal(
            &serde_json::to_value(&preparation.limits).expect("limits serialize to JSON"),
            &expected_value["limits"],
            id,
        );
        assert_eq!(
            preparation.container_report,
            text(expected_value, "containerReport")
        );
        assert_json_equal(
            &serde_json::to_value(&preparation.command).expect("command serializes to JSON"),
            &expected_value["command"],
            id,
        );
        let expected_lines: Vec<String> = strings(&expected_value["lines"]);
        match &preparation.pass_one_line {
            Some(line) => assert_eq!(expected_lines, vec![line.clone()], "{id}: pass-one line"),
            None => assert!(expected_lines.is_empty(), "{id}: one-pass prints no line"),
        }
        match &preparation.pass_one {
            Some(pass_one) => {
                assert_json_equal(
                    &serde_json::to_value(&pass_one.command)
                        .expect("pass-one command serializes to JSON"),
                    &expected_pass_one["command"],
                    id,
                );
            }
            None => assert!(
                expected_pass_one.is_null(),
                "{id}: one-pass has no pass-one result"
            ),
        }
        let header: GitMutationCampaignManifestHeader<'_> = GitMutationCampaignManifestHeader {
            base_image: "base-image",
            tool_sha256: "tool-sha256",
            container: "container-id",
            command: preparation.command.as_slice(),
            baseline_proof: None,
            pass: None,
        };
        let manifest_value: Value = preparation
            .manifest_value(&header, None)
            .expect("the manifest serializes to JSON");
        assert_json_equal(&manifest_value, &expected_value["manifest"], id);
    }
}
