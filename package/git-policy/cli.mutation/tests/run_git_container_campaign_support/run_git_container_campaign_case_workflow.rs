//! Shared case setup for composing isolated Git container campaign workflows.
//!
//! What:
//!  Builds the recording effects and workflow from one fixture case and disposable folder.
//! Why:
//!  Definition,
//!  baseline and hook replays start from the same environment,
//!  paths and fixture controls.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const effects = recordingEffects(caseInput); const workflow = compose(caseInput, effects);
//! ```

/// Import the fixture readers.
use crate::run_git_container_campaign_fixture_values::{
    environment_of,
    fixture_controls,
    fixture_harness,
    inspect_of,
    replace_root,
    repository_root_text,
    strings,
};
/// Import the recording effects.
use crate::run_git_container_campaign_recording_effects::{
    RecordingEffects,
    RecordingState,
    run_mode_of,
};
/// Import the environment gate image reader.
use git_policy_cli_mutation::git_campaign_inputs_gate_image_tag::gate_image_of;
/// Import the campaign input record.
use git_policy_cli_mutation::git_mutation_container_campaign::{
    GitMutationCampaignError,
    GitMutationCampaignInput,
};
/// Import the effects seam.
use git_policy_cli_mutation::run_git_container_campaign_effects::GitContainerCampaignEffects;
/// Import the workflow composition.
use git_policy_cli_mutation::run_git_container_campaign_workflow::{
    GitContainerCampaignWorkflow,
    GitContainerCampaignWorkflowInput,
    build_git_container_campaign_workflow,
};
/// Import the JSON value type.
use serde_json::Value;
/// Import the borrowed path type.
use std::path::Path;
/// Import shared references.
use std::sync::Arc;

/// Build local inert effects and their shared state for one fixture case.
pub fn recording_effects(
    fixture: &Value,
    case_input: &Value,
) -> (Arc<RecordingState>, Arc<RecordingEffects>) {
    let state: Arc<RecordingState> =
        Arc::new(RecordingState::new(inspect_of(&case_input["inspect"])));
    let effects: RecordingEffects = RecordingEffects {
        state: Arc::clone(&state),
        controls: fixture_controls(fixture),
        harness: fixture_harness(fixture),
        run_mode: run_mode_of(case_input),
    };
    return (state, Arc::new(effects));
}

/// Build the workflow for one fixture case with the supplied effects.
pub fn build_case_workflow(
    case_input: &Value,
    case_root: &Path,
    effects: Arc<dyn GitContainerCampaignEffects>,
) -> Result<GitContainerCampaignWorkflow, GitMutationCampaignError> {
    let root_text: String = case_root.to_string_lossy().into_owned();
    let mut environment = environment_of(&case_input["environment"]);
    for entry in environment.values_mut() {
        *entry = replace_root(entry.as_str(), root_text.as_str());
    }
    let argv: Vec<String> = strings(&case_input["args"]);
    let gate_image = gate_image_of(&environment);
    let repo_root: String = repository_root_text();
    let working_directory: String = root_text;
    let bin_directory: String = format!("{repo_root}/package/git-policy/cli/bin");
    let scratch_base: String =
        format!("{repo_root}/package/git-policy/cli/node_modules/.monochromatic");
    let campaign: GitMutationCampaignInput<'_> = GitMutationCampaignInput {
        argv: argv.as_slice(),
        environment: &environment,
        working_directory: working_directory.as_str(),
        bin_directory: bin_directory.as_str(),
        gate_image: &gate_image,
    };
    let input: GitContainerCampaignWorkflowInput<'_> = GitContainerCampaignWorkflowInput {
        campaign,
        scratch_base: scratch_base.as_str(),
    };
    return build_git_container_campaign_workflow(&input, effects);
}
