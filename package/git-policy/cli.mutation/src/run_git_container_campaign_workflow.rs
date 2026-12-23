//! Composing and running the Git container mutation campaign workflow.
//!
//! What:
//!  Builds the shared campaign definition from the wrapper preparation,
//!  key parts and hooks,
//!  and runs it through the shared campaign runner.
//! Why:
//!  The executable and isolated workflow tests share one composition and one refusal surface.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // await runCampaign({ testImage, mutationImage, keyParts, baselineProof, beforeBuild, afterReport, manifest });
//! ```

/// Import the shared campaign definition and hook trait.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_plan_campaign_definition::{
    CampaignDefinition,
    CampaignHooks,
    PassOneDefinition,
};
/// Import the shared runner entry point and its error.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_runtime_runner::run_campaign;
/// What:
/// `CampaignRuntimeError` is the shared campaign runner's typed failure;
/// its sibling `GitMutationCampaignError` holds preparation refusals instead.
/// Why:
/// the run error enum carries this type for runner failures.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_runtime_error::CampaignRuntimeError;
/// Import the shared execution limits record.
use git_policy_cli_container_tests::gate_proof::ExecutionLimits;
/// Import the campaign command integration point.
use crate::git_mutation_campaign_command::GitMutationSharedCampaignCommandBuilder;
/// Import the container campaign preparation and its error.
use crate::git_mutation_container_campaign::{
    GitMutationCampaignError,
    GitMutationCampaignInput,
    GitMutationCampaignPreparation,
    prepare_container_campaign,
};
/// Import the pass-one test selection integration point.
use crate::git_mutation_pass_one::GitMutationSharedSelectTestsArguments;
/// Import the campaign key parts and controls key builders.
use crate::planted_evidence_key_parts::campaign_key_parts;
/// What:
/// `controls_key_of` builds the controls key bytes a campaign record names;
/// its sibling `campaign_key_parts` builds the campaign key parts instead.
/// Why:
/// the workflow builds the controls key from its plan before it runs the campaign.
use crate::planted_evidence_record::controls_key_of;
/// Import the hooks implementation.
use crate::run_git_container_campaign_hooks::GitContainerCampaignHooks;
/// Import the effects seam.
use crate::run_git_container_campaign_effects::GitContainerCampaignEffects;
/// Import standard formatting for failures.
use std::fmt;
/// Import shared references between hooks and definition.
use std::sync::Arc;

/// Inputs for composing one campaign workflow.
///
/// What:
///  Combines the preparation input with the wrapper scratch base.
/// Why:
///  The scratch base belongs to the wrapper binary while preparation handles options and pass one.
pub struct GitContainerCampaignWorkflowInput<'text> {
    /// Arguments,
    /// environment,
    /// paths and gate image of the campaign.
    pub campaign: GitMutationCampaignInput<'text>,
    /// Shared scratch directory that receives the build context.
    pub scratch_base: &'text str,
}

/// One composed campaign whose hooks are reachable for isolated tests.
///
/// What:
///  Owns the definition,
///  concrete hooks,
///  preparation and key parts.
/// Why:
///  Production runs the definition and tests inspect its fields and call its hooks.
pub struct GitContainerCampaignWorkflow {
    /// Shared campaign definition handed to the runner.
    pub definition: CampaignDefinition,
    /// Concrete hooks also stored in the definition.
    pub hooks: Arc<GitContainerCampaignHooks>,
    /// Wrapper preparation that produced the definition.
    pub preparation: GitMutationCampaignPreparation,
    /// Key parts of the campaign evidence directory.
    pub key_parts: Vec<String>,
}

/// A failure from composing or running one campaign.
///
/// What:
///  Separates preparation refusals from runner failures.
/// Why:
///  The executable prints the same JavaScript-shaped name and sentence as the reference.
#[derive(Debug)]
pub enum GitContainerCampaignRunError {
    /// Preparation or key-part refusal.
    Preparation(
        /// What:
        /// `GitMutationCampaignError` is this crate's typed refusal for campaign preparation and key parts;
        /// its sibling `CampaignRuntimeError` holds runner failures instead.
        /// Why:
        /// a preparation refusal keeps its own error type so its name and sentence print unchanged.
        GitMutationCampaignError,
    ),
    /// Shared campaign runner failure.
    Runner(
        /// What:
        /// `CampaignRuntimeError` is the shared campaign runner's typed failure;
        /// its sibling `GitMutationCampaignError` holds preparation refusals instead.
        /// Why:
        /// a runner failure keeps its own error type so its name and sentence print unchanged.
        CampaignRuntimeError,
    ),
}

/// Methods that render the failure name and sentence.
impl GitContainerCampaignRunError {
    /// Answer the JavaScript class name.
    pub fn name(&self) -> &str {
        return match self {
            GitContainerCampaignRunError::Preparation(error) => error.name(),
            GitContainerCampaignRunError::Runner(error) => error.name(),
        };
    }

    /// Answer the JavaScript `String(error)` form.
    pub fn js_string(&self) -> String {
        return match self {
            GitContainerCampaignRunError::Preparation(error) => {
                format!("{}: {error}", error.name())
            }
            GitContainerCampaignRunError::Runner(error) => error.js_string(),
        };
    }
}

/// Render the failure sentence.
impl fmt::Display for GitContainerCampaignRunError {
    /// Write the message without extra decoration.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return match self {
            GitContainerCampaignRunError::Preparation(error) => write!(formatter, "{error}"),
            GitContainerCampaignRunError::Runner(error) => write!(formatter, "{}", error.message()),
        };
    }
}

/// Mark the failure as a standard error.
impl std::error::Error for GitContainerCampaignRunError {}

/// Wrap a preparation refusal.
impl From<GitMutationCampaignError> for GitContainerCampaignRunError {
    /// Keep the preparation branch.
    fn from(error: GitMutationCampaignError) -> Self {
        return GitContainerCampaignRunError::Preparation(error);
    }
}

/// Wrap a shared runner refusal.
impl From<CampaignRuntimeError> for GitContainerCampaignRunError {
    /// Keep the runner branch.
    fn from(error: CampaignRuntimeError) -> Self {
        return GitContainerCampaignRunError::Runner(error);
    }
}

/// Build the campaign definition,
/// key parts and hooks without running the campaign.
///
/// What:
///  Prepares options and pass one,
///  prints the pass-one line,
///  computes key parts and composes the definition and hooks.
/// Why:
///  Tests replay the composition with inert effects and no container.
pub fn build_git_container_campaign_workflow(
    input: &GitContainerCampaignWorkflowInput<'_>,
    effects: Arc<dyn GitContainerCampaignEffects>,
) -> Result<GitContainerCampaignWorkflow, GitMutationCampaignError> {
    let preparation: GitMutationCampaignPreparation = prepare_container_campaign(
        &input.campaign,
        &GitMutationSharedSelectTestsArguments,
        &GitMutationSharedCampaignCommandBuilder,
    )?;
    if let Some(line) = preparation.pass_one_line.as_ref() {
        effects.log_line(line.as_str());
    }
    let execution_limits: ExecutionLimits = ExecutionLimits {
        memory: preparation.limits.memory.clone(),
        pids_limit: preparation.limits.pids_limit,
    };
    let controls = effects.controls();
    let harness: String = effects.harness();
    let key_parts: Vec<String> = campaign_key_parts(
        &controls_key_of(controls.as_slice()),
        harness.as_str(),
        &execution_limits,
    )?;
    let hooks: Arc<GitContainerCampaignHooks> = Arc::new(GitContainerCampaignHooks::new(
        preparation.clone(),
        input.campaign.environment.clone(),
        Arc::clone(&effects),
    ));
    let pass_one: Option<PassOneDefinition> = preparation
        .pass_one
        .as_ref()
        .map(|found| return PassOneDefinition {
            command: found.command.clone(),
        });
    let hook_object: Arc<dyn CampaignHooks> = Arc::clone(&hooks) as Arc<dyn CampaignHooks>;
    let definition: CampaignDefinition = CampaignDefinition {
        test_image: preparation.test_image.clone(),
        mutation_image: preparation.mutation_image.clone(),
        test_image_hint: preparation.test_image_hint.clone(),
        scratch_base: String::from(input.scratch_base),
        context_prefix: preparation.context_prefix.clone(),
        evidence_root: preparation.evidence_root.clone(),
        evidence_prefix: preparation.evidence_prefix.clone(),
        limits: preparation.limits.clone(),
        container_report: preparation.container_report.clone(),
        command: preparation.command.clone(),
        pass_one,
        key_parts: key_parts.clone(),
        hooks: Some(hook_object),
    };
    return Ok(GitContainerCampaignWorkflow {
        definition,
        hooks,
        preparation,
        key_parts,
    });
}

/// Compose and run one campaign through the shared Rust runner.
///
/// What:
///  Builds the workflow and calls `run_campaign` with its definition.
/// Why:
///  The production executable runs the same shared engine path as the other products.
pub async fn run_git_container_campaign_with_shared_runner(
    input: &GitContainerCampaignWorkflowInput<'_>,
    effects: Arc<dyn GitContainerCampaignEffects>,
) -> Result<(), GitContainerCampaignRunError> {
    let workflow = build_git_container_campaign_workflow(input, effects)?;
    run_campaign(&workflow.definition).await?;
    return Ok(());
}
