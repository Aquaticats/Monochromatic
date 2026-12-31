//! The Git container mutation campaign executable.
//!
//! What:
//!  Reads the process arguments,
//!  environment,
//!  working directory,
//!  gate image and shared scratch base,
//!  then composes and runs the campaign over the production effects.
//! Why:
//!  It is the Rust equivalent of `package/git-policy/cli/bin/mutate-native-container.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node bin/mutate-native-container.ts --memory 2g --file src/part.rs
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the clap parser derive and trait.
use clap::Parser;
/// Import the repository root helper for the wrapper's bin and scratch paths.
use git_policy_cli_container_tests::container_image_base_image_constants::repository_root;
/// Import the shared native scratch base.
use git_policy_cli_container_tests::image_retention_scratch::native_scratch_base;
/// Import the environment gate image reader.
use git_policy_cli_mutation::git_campaign_inputs_gate_image_tag::gate_image_of;
/// Import the campaign input record and gate image type.
use git_policy_cli_mutation::git_mutation_container_campaign::GitMutationCampaignInput;
/// Import the gate image type for the record field.
use git_policy_cli_mutation::git_mutation_gate_image_arguments::GitMutationGateImage;
/// Import the production campaign effects.
use git_policy_cli_mutation::run_git_container_campaign_effects::NativeGitContainerCampaignEffects;
/// Import the workflow composition and shared runner call.
use git_policy_cli_mutation::run_git_container_campaign_workflow::{
    GitContainerCampaignWorkflowInput,
    run_git_container_campaign_with_shared_runner,
};
/// Import the sorted environment map and shared references.
use std::collections::BTreeMap;
/// Import standard error writing and the process exit status.
/// What:
/// `Write` is the trait that lets the binary write its refusal text to standard error,
/// and `ExitCode` is the status a Rust `main` returns and flushes its streams before it;
/// its sibling `process::exit` would end the process without flushing.
/// Why:
/// the binary prints a failed action on standard error and answers a nonzero exit code.
use std::io::Write;
/// What:
/// `ExitCode` is the status a Rust `main` returns;
/// its sibling `process::exit` would end the process without flushing its streams.
/// Why:
/// the binary answers a nonzero exit code when its campaign action fails.
use std::process::ExitCode;
/// Import shared reference for the effects seam.
use std::sync::Arc;

/// What:
///  The command line accepted by the campaign executable.
/// Why:
///  Clap owns the command name while the raw arguments keep the shared option parser's exact grammar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const options = process.argv.slice(2);
/// ```
#[derive(Debug, Parser)]
#[command(
    name = "run_git_container_campaign",
    disable_help_flag = true,
    disable_version_flag = true
)]
struct GitContainerCampaignCli {
    /// Raw arguments after the program name,
    /// including hyphen-prefixed options.
    #[arg(
        value_name = "argument",
        trailing_var_arg = true,
        allow_hyphen_values = true
    )]
    arguments: Vec<String>,
}

/// Read the current working directory as text.
fn working_directory_text() -> Result<String, std::io::Error> {
    let directory = std::env::current_dir()?;
    return Ok(directory.to_string_lossy().into_owned());
}

/// Run the executable and return its process exit status.
///
/// What:
///  Parses arguments,
///  gathers process inputs,
///  builds the production workflow input and runs it.
/// Why:
///  A preparation or runner refusal prints its JavaScript-shaped name and sentence and exits one.
async fn run() -> ExitCode {
    let cli: GitContainerCampaignCli = GitContainerCampaignCli::parse();
    let environment: BTreeMap<String, String> = std::env::vars().collect();
    let working_directory: String = match working_directory_text() {
        Ok(found) => found,
        Err(error) => {
            let stderr_handle = std::io::stderr();
            let mut stderr = stderr_handle.lock();
            let _written: std::io::Result<()> = writeln!(stderr, "Error: {error}");
            return ExitCode::FAILURE;
        }
    };
    let gate_image: GitMutationGateImage<'_> = gate_image_of(&environment);
    let bin_directory_path = repository_root()
        .join("package")
        .join("git-policy")
        .join("cli")
        .join("bin");
    let bin_directory: String = bin_directory_path.to_string_lossy().into_owned();
    let scratch_base: String = native_scratch_base().to_string_lossy().into_owned();
    let campaign: GitMutationCampaignInput<'_> = GitMutationCampaignInput {
        argv: cli.arguments.as_slice(),
        environment: &environment,
        working_directory: working_directory.as_str(),
        bin_directory: bin_directory.as_str(),
        gate_image: &gate_image,
    };
    let input: GitContainerCampaignWorkflowInput<'_> = GitContainerCampaignWorkflowInput {
        campaign,
        scratch_base: scratch_base.as_str(),
    };
    let effects = Arc::new(NativeGitContainerCampaignEffects);
    let outcome = run_git_container_campaign_with_shared_runner(&input, effects).await;
    return match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let stderr_handle = std::io::stderr();
            let mut stderr = stderr_handle.lock();
            let _written: std::io::Result<()> = writeln!(stderr, "{}", error.js_string());
            ExitCode::FAILURE
        }
    };
}

/// Start the executable and hand its typed exit status to the operating system.
#[tokio::main]
async fn main() -> ExitCode {
    return run().await;
}
