//! What:
//!  One ZFS binding guest recipe step for the cancel-and-settle driver.
//! Why:
//!  The TypeScript driver delegates create,
//!  prepare and destroy to the binding's guest recipe.
//!  The shared guest option module owns the argument words and refusal text;
//!  this binding names the injected recipe path so disposable fixtures stay isolated.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await runGuestRecipeStep({ name, logDirectory, step, backend });
//! ```
/// Import the injectable process boundary the step commands run through.
///
/// What:
///     `ProgramRunner` is the trait whose real implementation starts host processes and whose fake records them;
///     its sibling calling the operating system directly would make the recipe step untestable without a guest.
/// Why:
///     the recipe step runs through the passed runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the visible step command wrapper the recipe step runs through.
///
/// What:
///     `run_visible_step_command` runs one step command with its output visible on the terminal;
///     its sibling `run_quiet_step_command` would hide the recipe's own error output.
/// Why:
///     the driver's recipe steps show the recipe's output so a failing step can be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runVisibleStepCommand } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_step_commands::run_visible_step_command;
/// Import the resolved backend record the argument words are built from.
///
/// What:
///     `GuestBackend` holds the chosen backend's record;
///     its sibling the smaller script words record carries no backend name for the recipe words.
/// Why:
///     `guest_recipe_argument_words_for` builds the recipe step's argument words from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestBackend } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
/// Import the timeout bound for one recipe step.
///
/// What:
///     `RECIPE_STEP_TIMEOUT_MS` is the bound in milliseconds one visible recipe step may take;
///     its sibling a literal here would drift from the shared bounds.
/// Why:
///     the recipe step's quiet command request is bounded by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RECIPE_STEP_TIMEOUT_MS } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::RECIPE_STEP_TIMEOUT_MS;
/// Import the record of a guest's name and log folder.
///
/// What:
///     `GuestFacts` holds the guest's `mvm` name and the host log folder its commands write to;
///     its sibling passing the two strings separately would let them drift apart.
/// Why:
///     the recipe step builds its request from the chosen guest's two host-side facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestFacts } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
/// Import the shared recipe step request and failure helpers.
///
/// What:
///     `guest_recipe_argument_words_for` builds the step's argument words with the injected recipe path,
///     `guest_recipe_step_failure` builds the failure message for a nonzero step exit,
///     and `recipe_step_request_for_chosen` builds the request from the step and guest facts;
///     their sibling writing the argument words here would drift from the shared recipe contract.
/// Why:
///     the recipe step builds its request and its failure through those helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   guestRecipeArgumentWordsFor, guestRecipeStepFailure, recipeStepRequestForChosen,
/// } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_options_recipe_step::{
    guest_recipe_argument_words_for,
    guest_recipe_step_failure,
    recipe_step_request_for_chosen,
};
/// Import the record of the guest name and log folder this run chose.
///
/// What:
///     `GuestChosen` holds the guest's name and the folder its host logs go in;
///     its sibling passing the two strings separately would let them drift apart.
/// Why:
///     the recipe step reads the chosen guest's name and log folder from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestChosen } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the refusal type this step answers on a failed recipe step.
///
/// What:
///     `GuestScriptRefusal` carries the refusal's class name and its sentence;
///     its sibling a bare `String` would lose the class name captured refusals compare.
/// Why:
///     the step's errors leave this function in that shared type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestScriptRefusal } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the request record one visible step command takes.
///
/// What:
///     `GuestQuietCommandRequest` holds one command's program,
///     argument words and timeout;
///     its sibling loose arguments would lose the logged step record.
/// Why:
///     the recipe step builds this request and hands it to the visible command wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestQuietCommandRequest } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_step_ending::GuestQuietCommandRequest;
/// Import the borrowed filesystem path type for the injected recipe path.
///
/// What:
///     `Path` is a borrowed filesystem path whose owned sibling is `PathBuf`;
///     its sibling a `String` would keep the platform separator in the path text.
/// Why:
///     the recipe step only lends the recipe path to the argument builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::Path;

/// Run one guest recipe step visibly and refuse a nonzero exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const status = await runVisibleStepCommand({ program: 'node', argumentWords, timeoutMilliseconds: RECIPE_STEP_TIMEOUT_MS });
/// if (status !== 0) throw new GuestDriverError(`the guest recipe's ${step} step exited ${status}`);
/// ```
pub fn run_recipe_step<Runner: ProgramRunner>(
    runner: &mut Runner,
    chosen: &GuestChosen,
    step: &str,
    backend: &GuestBackend,
    recipe_path: &Path,
) -> Result<(), GuestScriptRefusal> {
    // Build the recipe request from the chosen guest's two host-side facts.
    let facts: GuestFacts = GuestFacts {
        name: chosen.name.clone(),
        log_dir: chosen.log_dir.clone(),
    };
    let request = recipe_step_request_for_chosen(step, &[], &facts);
    // Resolve argument words with the injected recipe path and the selected backend.
    let argument_words: Vec<String> =
        guest_recipe_argument_words_for(recipe_path, &request, backend);
    let quiet_request: GuestQuietCommandRequest = GuestQuietCommandRequest {
        program: String::from("node"),
        argument_words,
        timeout_milliseconds: RECIPE_STEP_TIMEOUT_MS,
    };
    // Run the recipe driver with inherited streams, as the TypeScript wrapper does.
    let status: i32 = run_visible_step_command(runner, &quiet_request)?;
    if status == 0 {
        return Ok(());
    }
    // Convert the shared recipe failure into the guest driver refusal class.
    let failure = guest_recipe_step_failure(step, status);
    return Err(GuestScriptRefusal::guest_driver(
        failure.message().to_owned(),
    ));
}
