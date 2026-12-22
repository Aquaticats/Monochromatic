//! One guest recipe step started through the injected program runner.

use crate::guest_options_backend::GuestBackend;
use crate::guest_options_bounds::RECIPE_STEP_TIMEOUT_MS;
use crate::guest_options_error::GuestDriverError;
use crate::guest_options_recipe_step::{
    GuestRecipeStepRequest, guest_recipe_argument_words,
};
use crate::guest_script_step_ending::{step_text_of, timeout_refusal};
use crate::release_smoke_running_a_command::CommandOutcome;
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
