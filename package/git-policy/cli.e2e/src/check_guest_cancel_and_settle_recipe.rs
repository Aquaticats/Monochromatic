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
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_execution_step_commands::run_visible_step_command;
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
use git_policy_cli_container_tests::guest_options_bounds::RECIPE_STEP_TIMEOUT_MS;
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::guest_options_recipe_step::{
    guest_recipe_argument_words_for,
    guest_recipe_step_failure,
    recipe_step_request_for_chosen,
};
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_step_ending::GuestQuietCommandRequest;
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
