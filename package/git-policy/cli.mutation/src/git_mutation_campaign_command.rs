//! What:
//!  The Git wrapper's campaign command request and its Git-specific tail.
//! Why:
//!  The shared engine owns the fixed cargo-mutants options,
//!  while the wrapper appends the feature switch,
//!  examine patterns,
//!  scopes and baseline skip,
//!  in that order.
//!  The shared Rust `campaign_files_build::campaign_command` builder
//!  supplies the fixed prefix and exclusions.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // campaignCommand({ outputDirectory: '/work/mutation-report', timeoutSeconds, buildTimeoutSeconds, additionalExclusions: [], tail });
//! ```

/// Import the shared campaign command request and builder.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_files_build::{
    CampaignCommandInput,
    campaign_command as shared_campaign_command,
};

/// Fixed cargo-mutants arguments that enable the test-only switches in every mutant run.
const FEATURE_ARGUMENTS: &[&str] = &["--cargo-arg=--features", "--cargo-arg=test-only-switches"];
/// Cargo-mutants flag that takes one mutant-name pattern.
const EXAMINE_FLAG: &str = "--re";
/// Cargo-mutants flag that takes one source-file scope.
const SCOPE_FLAG: &str = "--file";

/// What:
///  The inputs `mutate-native-container.ts` passes to the shared campaign command builder.
/// Why:
///  The request keeps the shared prefix's inputs typed over the shared Rust builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Request = { outputDirectory: string; timeoutSeconds: number; buildTimeoutSeconds: number; additionalExclusions: string[]; tail: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitMutationCampaignCommandRequest {
    /// Report directory inside the campaign container.
    pub output_directory: String,
    /// Per-mutant test timeout in seconds.
    pub timeout_seconds: u64,
    /// Per-mutant build timeout in seconds.
    pub build_timeout_seconds: u64,
    /// Product exclusions added after the repository-wide exclusions.
    pub additional_exclusions: Vec<String>,
    /// Product options placed at the end of the command.
    pub tail: Vec<String>,
}

/// What:
///  Typed integration point for the shared `campaignCommand` helper.
/// Why:
///  The shared Rust engine owns the fixed prefix and exclusion arguments,
///  and this trait keeps existing typed callers injectable while the shared builder is available below.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// campaignCommand(request);
/// ```
pub trait GitMutationCampaignCommandBuilder {
    /// Build the complete cargo-mutants argument array.
    fn campaign_command(
        &self,
        request: &GitMutationCampaignCommandRequest,
    ) -> Vec<String>;
}

/// What:
///  Build the complete cargo-mutants argument array through the shared Rust engine.
/// Why:
///  The wrapper passes its request to the shared builder so the fixed prefix,
///  exclusions and product tail keep one implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// campaignCommand(request);
/// ```
pub fn campaign_command(request: &GitMutationCampaignCommandRequest) -> Vec<String> {
    // What: Convert the wrapper request into the shared builder's typed input.
    // Why:  The native wrapper leaves `useProjectConfig` unset in TypeScript,
    //       so the shared input asks for `--no-config` as the default does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return campaignCommand({ ...request, useProjectConfig: false });
    // ```
    let input: CampaignCommandInput<'_> = CampaignCommandInput {
        output_directory: request.output_directory.as_str(),
        timeout_seconds: request.timeout_seconds,
        build_timeout_seconds: request.build_timeout_seconds,
        additional_exclusions: request.additional_exclusions.as_slice(),
        tail: request.tail.as_slice(),
        use_project_config: false,
    };
    return shared_campaign_command(&input);
}

/// What:
///  The shared-engine builder for the Git wrapper's campaign command.
/// Why:
///  Existing callers keep their trait objects,
///  and production code can inject this type to reach the shared Rust builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const builder = (request) => campaignCommand(request);
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct GitMutationSharedCampaignCommandBuilder;

/// Implement the campaign command integration point through the shared Rust engine.
impl GitMutationCampaignCommandBuilder for GitMutationSharedCampaignCommandBuilder {
    /// Build the complete campaign command through the shared helper.
    fn campaign_command(
        &self,
        request: &GitMutationCampaignCommandRequest,
    ) -> Vec<String> {
        return crate::git_mutation_campaign_command::campaign_command(request);
    }
}

/// What:
///  The parts of the campaign command the Git wrapper owns.
/// Why:
///  The feature switch must come before the first bare `--`,
///  and examine,
///  scopes and baseline skip follow in command-line order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TailInput = { examine: string[]; scopes: string[]; baselineSkip: string[] };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct GitMutationCampaignTailInput<'text> {
    /// Mutant-name patterns in command-line order.
    pub examine: &'text [String],
    /// Validated `--file` scopes in command-line order.
    pub scopes: &'text [String],
    /// Trailing baseline skip arguments,
    /// empty when the environment names no test.
    pub baseline_skip: &'text [String],
}

/// What:
///  Build the Git wrapper's campaign command tail.
/// Why:
///  The tail carries the test-only feature,
///  every examine pattern,
///  every scope and the optional baseline skip.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ['--cargo-arg=--features', '--cargo-arg=test-only-switches', ...examine.flatMap((pattern) => ['--re', pattern]), ...scopes.flatMap((scope) => ['--file', scope]), ...baselineSkipArguments()];
/// ```
pub fn campaign_command_tail(input: &GitMutationCampaignTailInput<'_>) -> Vec<String> {
    let mut tail: Vec<String> = Vec::new();
    for argument in FEATURE_ARGUMENTS {
        tail.push(String::from(*argument));
    }
    for pattern in input.examine {
        tail.push(String::from(EXAMINE_FLAG));
        tail.push(pattern.clone());
    }
    for scope in input.scopes {
        tail.push(String::from(SCOPE_FLAG));
        tail.push(scope.clone());
    }
    tail.extend(input.baseline_skip.iter().cloned());
    return tail;
}
