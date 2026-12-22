//! What:
//!  Check the campaign manifest's optional proof,
//!  pass and dynamic extra field.
//! Why:
//!  The captured manifest has none of those fields,
//!  and the callback must still add each when a caller supplies it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // manifest({ baseImage, toolSha256, container, command, baselineProof, pass }) with an extra field
//! ```

/// Import the shared fixture field reader and sample crate materializer.
use crate::support::{
    materialize_fixture_crate,
    text,
};
/// Import the campaign command builder integration point and request.
use git_policy_cli_mutation::git_mutation_campaign_command::{
    GitMutationCampaignCommandBuilder,
    GitMutationCampaignCommandRequest,
};
/// Import the manifest header and extra field.
use git_policy_cli_mutation::git_mutation_campaign_manifest::{
    GitMutationCampaignManifestHeader,
    GitMutationManifestExtraField,
};
/// Import the campaign preparation under test.
use git_policy_cli_mutation::git_mutation_container_campaign::{
    GitMutationCampaignInput,
    prepare_container_campaign,
};
/// Import the gate image input record.
use git_policy_cli_mutation::git_mutation_gate_image_arguments::GitMutationGateImage;
/// Import the pass-one selector integration point.
use git_policy_cli_mutation::git_mutation_pass_one::GitMutationSelectTestsArguments;
/// Import the shared mutation tooling error type.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_error::CargoMutantsToolingError;
/// Import the parsed JSON value type.
use serde_json::Value;

/// Command builder that returns a fixed placeholder command.
struct PlaceholderCommandBuilder;

/// Return a fixed placeholder command for this one-pass case.
impl GitMutationCampaignCommandBuilder for PlaceholderCommandBuilder {
    /// Answer the placeholder command.
    fn campaign_command(
        &self,
        _request: &GitMutationCampaignCommandRequest,
    ) -> Vec<String> {
        return vec![String::from("cargo"), String::from("mutants")];
    }
}

/// Selector that reports an unexpected call.
struct UncalledSelector;

/// Refuse selection when a one-pass case must not reach pass one.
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

/// Check the manifest adds optional proof,
/// pass and extra fields.
#[test]
fn git_mutation_container_manifest_adds_optional_and_extra_fields() {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../fixtures/git-mutation-options/container.json"
    ))
    .expect("the container fixture is JSON");
    let gate_image_fixture: &Value = &fixture["gateImage"];
    let repository: &str = text(gate_image_fixture, "repository");
    let default_tag: &str = text(gate_image_fixture, "defaultTag");
    let crate_folder = materialize_fixture_crate();
    let working_directory: String = crate_folder.path().to_string_lossy().into_owned();
    let argv: Vec<String> = vec![String::from("--file"), String::from("src/alpha.rs")];
    let environment = std::collections::BTreeMap::new();
    let gate_image: GitMutationGateImage<'_> = GitMutationGateImage {
        repository,
        from_tag: default_tag,
    };
    let input: GitMutationCampaignInput<'_> = GitMutationCampaignInput {
        argv: argv.as_slice(),
        environment: &environment,
        working_directory: working_directory.as_str(),
        bin_directory: "/repo/package/git-policy/cli/bin",
        gate_image: &gate_image,
    };
    let preparation =
        prepare_container_campaign(&input, &UncalledSelector, &PlaceholderCommandBuilder)
            .expect("the one-pass preparation succeeds");
    let header: GitMutationCampaignManifestHeader<'_> = GitMutationCampaignManifestHeader {
        base_image: "base",
        tool_sha256: "tool",
        container: "container",
        command: preparation.command.as_slice(),
        baseline_proof: Some("/work/target/verification/native-proof"),
        pass: Some(2),
    };
    let extra: GitMutationManifestExtraField = GitMutationManifestExtraField {
        field: String::from("plantedControlsDeferred"),
        value: serde_json::Value::Bool(true),
    };
    let manifest: Value = preparation
        .manifest_value(&header, Some(&extra))
        .expect("the manifest serializes to JSON");
    assert_eq!(
        manifest["baselineProof"],
        Value::String(String::from("/work/target/verification/native-proof"))
    );
    assert_eq!(manifest["pass"], Value::from(2));
    assert_eq!(manifest["plantedControlsDeferred"], Value::Bool(true));
}
