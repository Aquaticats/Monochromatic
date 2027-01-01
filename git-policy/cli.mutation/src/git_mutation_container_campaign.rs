//! What:
//!  Launch preparation of the native wrapper's container mutation campaign.
//! Why:
//!  The module parses the Git wrapper's options,
//!  builds its campaign command request and tail,
//!  resolves the evidence root and runs pass-one preparation when two passes are asked for.
//!  It performs no campaign,
//!  container or systemd operation.
//!  Captured from `package/git-policy/cli/bin/mutate-native-container.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const command = campaignCommand({ outputDirectory: containerReport, timeoutSeconds, buildTimeoutSeconds, additionalExclusions: [], tail });
//! // const passOne = passes === 2 ? await passOneFor({ crateDirectory, scopes, command }) : undefined;
//! // await runCampaign({ testImage, mutationImage, ..., command, ...(passOne ? { passOne: { command: passOne.command } } : {}) });
//! ```

/// Import the campaign command request,
/// tail builder and builder integration point.
use crate::git_mutation_campaign_command::{
    GitMutationCampaignCommandBuilder,
    GitMutationCampaignCommandRequest,
    GitMutationCampaignTailInput,
    campaign_command_tail,
};
/// Import the manifest records and builder.
use crate::git_mutation_campaign_manifest::{
    GitMutationCampaignManifest,
    GitMutationCampaignManifestHeader,
    GitMutationManifestExtraField,
    GitMutationPassOneManifest,
    campaign_manifest_value,
    manifest_limits_from,
};
/// Import the gate image input record this preparation names images from.
use crate::git_mutation_gate_image_arguments::GitMutationGateImage;
/// Import the campaign option helpers and their shared result record.
use crate::git_mutation_options::{
    baseline_skip_arguments_from_environment,
    parse_scopes,
    parse_timeout,
};
/// Import pass-one preparation,
/// its error and its selector integration point.
use crate::git_mutation_pass_one::{
    GitMutationPassOne,
    GitMutationPassOneError,
    GitMutationSelectTestsArguments,
    pass_one_for,
};
/// Import the shared campaign evidence directory prefix.
use git_policy_cli_container_tests::gate_proof::CAMPAIGN_PREFIX;
/// Import the shared container-limit tooling error.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_errors::CargoMutantsToolingError as ContainerToolingError;
/// Import the shared container limit parser and its typed input.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limit_options::{
    ParseContainerLimitOptionsInput,
    ParsedContainerLimitOptions,
    parse_container_limit_options,
};
/// Import the shared container limits record.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::ContainerLimits;
/// Import the shared result type of the timeout parser.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_campaign_options::TimeoutAndExamine;
/// Import the shared mutation-argument tooling error.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_error::CargoMutantsToolingError;
/// Import the typed pass count.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_passes::Passes;
/// Import the shared POSIX path join and resolve helpers.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_paths::{
    join_posix,
    resolve_posix,
};
/// Import the shared module-scanner tooling error.
use monochromatic_mutation_test_cli_cargo_mutants::rust_module_error::CargoMutantsToolingError as ScannerToolingError;
/// Import the environment map helper.
use std::collections::BTreeMap;
/// Import formatting for the campaign preparation error.
use std::fmt;

/// Report directory inside the campaign container.
pub const CONTAINER_REPORT_DIRECTORY: &str = "/work/mutation-report";
/// Hint appended to missing test image errors by the shared runner.
pub const TEST_IMAGE_HINT: &str = "; run native:test:container first";
/// Prefix of the throwaway campaign build context directory.
pub const CONTEXT_PREFIX: &str = "monochromatic-git-policy-cli-mutation-";
/// Environment variable that names another crate directory for pass one.
pub const CRATE_DIRECTORY_ENVIRONMENT_VARIABLE: &str = "NATIVE_MUTATION_CRATE_DIRECTORY";

/// What:
///  A failure of campaign preparation,
///  either from container limits or from the campaign option parsers.
/// Why:
///  The shared Rust crate keeps two tooling error records with the same TypeScript class name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CampaignError = CargoMutantsToolingError;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GitMutationCampaignError {
    /// A rejected container limit option.
    ContainerLimits(
        /// What:
        /// `ContainerToolingError` is the shared crate's typed refusal for container limit options;
        /// its sibling `CargoMutantsToolingError` holds campaign option refusals instead.
        /// Why:
        /// a rejected memory or CPU limit keeps its own container refusal type.
        ContainerToolingError,
    ),
    /// A rejected campaign option,
    /// pass-one input or environment path.
    Tooling(
        /// What:
        /// `CargoMutantsToolingError` is the shared crate's typed refusal for campaign options and paths;
        /// its sibling `ContainerToolingError` holds container limit refusals instead.
        /// Why:
        /// a rejected option,
        /// input or environment path keeps its own campaign refusal type.
        CargoMutantsToolingError,
    ),
    /// A rejected module scan or filterset name.
    Scanner(
        /// What:
        /// `ScannerToolingError` is the shared crate's typed refusal for module scans and filtersets;
        /// its sibling `CargoMutantsToolingError` holds option refusals instead.
        /// Why:
        /// a rejected scan or filterset name keeps its own scanner refusal type.
        ScannerToolingError,
    ),
}

/// Helpers that expose the TypeScript class name and message.
impl GitMutationCampaignError {
    /// The stable TypeScript error class name.
    pub fn name(&self) -> &'static str {
        return "CargoMutantsToolingError";
    }
}

/// Render either contained tooling error as its sentence.
impl fmt::Display for GitMutationCampaignError {
    /// Write the contained error's message.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return match self {
            GitMutationCampaignError::ContainerLimits(error) => {
                write!(formatter, "{error}")
            }
            GitMutationCampaignError::Tooling(error) => write!(formatter, "{error}"),
            GitMutationCampaignError::Scanner(error) => write!(formatter, "{error}"),
        };
    }
}

/// Mark the campaign error as a standard error.
impl std::error::Error for GitMutationCampaignError {}

/// Wrap a rejected container limit option.
impl From<ContainerToolingError> for GitMutationCampaignError {
    /// Place the container limit error in its variant.
    fn from(error: ContainerToolingError) -> Self {
        return GitMutationCampaignError::ContainerLimits(error);
    }
}

/// Wrap a rejected mutation argument.
impl From<CargoMutantsToolingError> for GitMutationCampaignError {
    /// Place the mutation argument error in its variant.
    fn from(error: CargoMutantsToolingError) -> Self {
        return GitMutationCampaignError::Tooling(error);
    }
}

/// Wrap a rejected module scan.
impl From<ScannerToolingError> for GitMutationCampaignError {
    /// Place the scanner error in its variant.
    fn from(error: ScannerToolingError) -> Self {
        return GitMutationCampaignError::Scanner(error);
    }
}

/// Wrap a pass-one rejection.
impl From<GitMutationPassOneError> for GitMutationCampaignError {
    /// Keep the contained error's branch.
    fn from(error: GitMutationPassOneError) -> Self {
        return match error {
            GitMutationPassOneError::Tooling(inner) => GitMutationCampaignError::Tooling(inner),
            GitMutationPassOneError::Scanner(inner) => GitMutationCampaignError::Scanner(inner),
        };
    }
}

/// What:
///  The inputs one container campaign preparation reads.
/// Why:
///  Arguments,
///  environment,
///  paths and gate image are explicit so tests never read process state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Input = { argv: string[]; environment: NodeJS.ProcessEnv; workingDirectory: string; binDirectory: string; gateImage: GateImage };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct GitMutationCampaignInput<'text> {
    /// Command-line arguments after the script path.
    pub argv: &'text [String],
    /// Process environment the wrapper reads.
    pub environment: &'text BTreeMap<String, String>,
    /// Directory relative paths resolve against.
    pub working_directory: &'text str,
    /// Directory that holds `mutate-native-container.ts`,
    /// the parent of the default crate directory.
    pub bin_directory: &'text str,
    /// Gate image repository and tag.
    pub gate_image: &'text GitMutationGateImage<'text>,
}

/// What:
///  Everything the campaign launch and its manifest need that is known before a container starts.
/// Why:
///  The preparation carries the shared engine inputs and the Git wrapper's own computed fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Preparation = { testImage: string; mutationImage: string; testImageHint: string; contextPrefix: string; evidenceRoot: string; evidencePrefix: string; limits: ContainerLimits; containerReport: string; command: string[]; commandRequest: CampaignCommandRequest; passOne?: PassOne; passOneLine?: string; scopes: string[] };
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct GitMutationCampaignPreparation {
    /// Tested gate image reference.
    pub test_image: String,
    /// Campaign image reference.
    pub mutation_image: String,
    /// Hint appended to missing test image errors.
    pub test_image_hint: String,
    /// Prefix of the throwaway build context directory.
    pub context_prefix: String,
    /// Evidence root directory.
    pub evidence_root: String,
    /// Campaign evidence directory prefix.
    pub evidence_prefix: String,
    /// Campaign container limits.
    pub limits: ContainerLimits,
    /// Report directory inside the container.
    pub container_report: String,
    /// Complete campaign command.
    pub command: Vec<String>,
    /// Request the command builder received.
    pub command_request: GitMutationCampaignCommandRequest,
    /// Pass-one selection when two passes were asked for.
    pub pass_one: Option<GitMutationPassOne>,
    /// Printed pass-one line when pass one ran.
    pub pass_one_line: Option<String>,
    /// Validated `--file` scopes.
    pub scopes: Vec<String>,
}

/// What:
///  Build the printed line describing the pass-one selection.
/// Why:
///  The launcher prints the module counts,
///  selected test targets and mutated modules before the campaign starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `Pass 1 selects the tests of ${libraryModules.length} of ${libraryModuleCount} library modules${testTargets.length === 0 ? '' : ` and the test targets ${testTargets.join(', ')}`} (the closure of the importers of ${mutatedModules.join(', ')}); pass 2 runs the whole suite on its survivors.`;
/// ```
fn pass_one_line(pass_one: &GitMutationPassOne) -> String {
    let scope = &pass_one.scope;
    let targets: String = if scope.test_targets.is_empty() {
        String::new()
    } else {
        format!(" and the test targets {}", scope.test_targets.join(", "))
    };
    return format!(
        "Pass 1 selects the tests of {} of {} library modules{} (the closure of the importers of {}); pass 2 runs the whole suite on its survivors.",
        scope.library_modules.len(),
        scope.library_module_count,
        targets,
        scope.mutated_modules.join(", ")
    );
}

/// What:
///  Prepare one container campaign launch without starting anything.
/// Why:
///  The preparation owns option parsing,
///  campaign command construction,
///  evidence root resolution and the pass-one selection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { limits, rest } = parseContainerLimitOptions({ options: process.argv.slice(2), acceptPidsLimit: true });
/// const { timeoutSeconds, buildTimeoutSeconds, examine, scopeOptions, passes } = parseTimeout(rest);
/// const scopes = parseScopes(scopeOptions);
/// const command = campaignCommand({ outputDirectory: containerReport, timeoutSeconds, buildTimeoutSeconds, additionalExclusions: [], tail: ['--cargo-arg=--features', '--cargo-arg=test-only-switches', ...examine.flatMap((p) => ['--re', p]), ...scopes.flatMap((s) => ['--file', s]), ...baselineSkipArguments()] });
/// ```
pub fn prepare_container_campaign(
    input: &GitMutationCampaignInput<'_>,
    select_tests: &dyn GitMutationSelectTestsArguments,
    command_builder: &dyn GitMutationCampaignCommandBuilder,
) -> Result<GitMutationCampaignPreparation, GitMutationCampaignError> {
    let no_valueless_flags: Vec<String> = Vec::new();
    let parsed_limits: ParsedContainerLimitOptions =
        parse_container_limit_options(&ParseContainerLimitOptionsInput {
            options: input.argv,
            accept_pids_limit: true,
            valueless_flags: no_valueless_flags.as_slice(),
        })?;
    let timeout: TimeoutAndExamine = parse_timeout(&parsed_limits.rest)?;
    let scopes: Vec<String> = parse_scopes(&timeout.scope_options)?;
    let baseline_skip: Vec<String> = baseline_skip_arguments_from_environment(input.environment)?;
    let tail: Vec<String> = campaign_command_tail(&GitMutationCampaignTailInput {
        examine: timeout.examine.as_slice(),
        scopes: scopes.as_slice(),
        baseline_skip: baseline_skip.as_slice(),
    });
    let request: GitMutationCampaignCommandRequest = GitMutationCampaignCommandRequest {
        output_directory: String::from(CONTAINER_REPORT_DIRECTORY),
        timeout_seconds: timeout.timeout_seconds,
        build_timeout_seconds: timeout.build_timeout_seconds,
        additional_exclusions: Vec::new(),
        tail,
    };
    let command: Vec<String> = command_builder.campaign_command(&request);
    let evidence_root: String = join_posix(&[input.working_directory, "target", "verification"]);
    let pass_one: Option<GitMutationPassOne> = if timeout.passes == Some(Passes::Two) {
        let crate_source: String = match input.environment.get(CRATE_DIRECTORY_ENVIRONMENT_VARIABLE)
        {
            Some(value) => String::from(value.as_str()),
            None => join_posix(&[input.bin_directory, ".."]),
        };
        let crate_directory: String = resolve_posix(input.working_directory, crate_source.as_str());
        Some(pass_one_for(
            crate_directory.as_str(),
            scopes.as_slice(),
            command.as_slice(),
            select_tests,
        )?)
    } else {
        None
    };
    let pass_one_line: Option<String> = pass_one.as_ref().map(pass_one_line);
    return Ok(GitMutationCampaignPreparation {
        test_image: input.gate_image.test_image_reference(),
        mutation_image: input.gate_image.mutation_image_reference(),
        test_image_hint: String::from(TEST_IMAGE_HINT),
        context_prefix: String::from(CONTEXT_PREFIX),
        evidence_root,
        evidence_prefix: String::from(CAMPAIGN_PREFIX),
        limits: parsed_limits.limits,
        container_report: String::from(CONTAINER_REPORT_DIRECTORY),
        command,
        command_request: request,
        pass_one,
        pass_one_line,
        scopes,
    });
}

/// Helpers that build the campaign manifest from one preparation.
impl GitMutationCampaignPreparation {
    /// Build the manifest JSON value the captured manifest callback returns.
    pub fn manifest_value(
        &self,
        header: &GitMutationCampaignManifestHeader<'_>,
        extra: Option<&GitMutationManifestExtraField>,
    ) -> Result<serde_json::Value, serde_json::Error> {
        let manifest: GitMutationCampaignManifest = GitMutationCampaignManifest {
            base_image: String::from(header.base_image),
            tool_sha256: String::from(header.tool_sha256),
            container: String::from(header.container),
            command: header.command.to_vec(),
            baseline_proof: header.baseline_proof.map(String::from),
            pass: header.pass,
            pass_one: self.pass_one.as_ref().map(GitMutationPassOneManifest::of),
            scopes: self.scopes.clone(),
            limits: manifest_limits_from(
                &self.limits,
                self.command_request.build_timeout_seconds,
                self.command_request.timeout_seconds,
            ),
        };
        return campaign_manifest_value(&manifest, extra);
    }
}
