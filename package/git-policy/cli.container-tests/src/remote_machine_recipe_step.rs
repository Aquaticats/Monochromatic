//! One guest recipe step started through the injected program runner.

/// Import the guest backend record that spells the recipe step's `mvm` words.
use crate::guest_options_backend::GuestBackend;
/// Import the bound the recipe step runs under,
/// longer than a host command's own bound.
use crate::guest_options_bounds::RECIPE_STEP_TIMEOUT_MS;
/// Import the guest driver refusal type a failed or timed-out recipe step answers with.
use crate::guest_options_error::GuestDriverError;
/// Import the recipe request record and the builder of its `mvm` argument words.
use crate::guest_options_recipe_step::{
    GuestRecipeStepRequest, guest_recipe_argument_words,
};
/// Import the step text builder and the timeout refusal sentence the failure names.
use crate::guest_script_step_ending::{step_text_of, timeout_refusal};
/// Import the command outcome record the runner answers with.
use crate::release_smoke_running_a_command::CommandOutcome;
/// Import the injectable program runner trait the recipe step runs through.
use crate::remote_machine_program_runner::RemoteMachineProgramRunner;

/// Run one recipe step and refuse a nonzero or stopped step.
pub fn run_guest_recipe_step<R: RemoteMachineProgramRunner>(
    runner: &mut R,
    name: &str,
    log_directory: &str,
    step: &str,
    extra_argument_words: &[String],
    backend: &GuestBackend,
) -> Result<(), GuestDriverError> {
    let request: GuestRecipeStepRequest = GuestRecipeStepRequest {
        name: name.to_owned(),
        log_directory: log_directory.to_owned(),
        step: step.to_owned(),
        extra_argument_words: extra_argument_words.to_vec(),
    };
    let args: Vec<String> = guest_recipe_argument_words(&request, backend);
    let outcome: CommandOutcome =
        runner.run_command("node", args.as_slice(), RECIPE_STEP_TIMEOUT_MS);
    let command: String = step_text_of("node", args.as_slice());
    if outcome.timed_out {
        return Err(GuestDriverError::new(timeout_refusal(
            command.as_str(),
            RECIPE_STEP_TIMEOUT_MS,
        )));
    }
    if outcome.status != 0 {
        return Err(GuestDriverError::new(format!(
            "the guest recipe's {step} step exited {}",
            outcome.status
        )));
    }
    return Ok(());
}
