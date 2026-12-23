//! What:
//!  The settling-command driver's whole-run step set:
//!  create,
//!  prepare,
//!  run the arm and destroy,
//!  in the shared whole-run order.
//! Why:
//!  The TypeScript driver spreads the recipe steps into the shared whole-run helper and supplies its own run step.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await runWholeGuestRun({ label: 'git-policy settling-command guest', chosen, keepGuest, steps: { ...recipeSteps, work: run } });
//! ```

/// Import the shared whole-run lifecycle and its traits.
/// What:
///     `GuestRunStepSet`,
/// `GuestRunReporter` and `run_whole_guest_run` own step order,
/// keep-guest and destruction after refusal.
/// Why:
///     The driver reuses the shared lifecycle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runWholeGuestRun } from './mvm-guest-whole-run.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_whole_run::{
    GuestRunReporter,
    GuestRunStepSet,
    run_whole_guest_run,
};

/// Import the shared recipe host command and runner seam.
/// What:
///     `recipe` runs one ZFS recipe step and `ProgramRunner` is the runner seam.
/// Why:
///     Create,
/// prepare and destroy are recipe steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recipe } from './mvm-guest-host-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::recipe;
/// Import the injectable program boundary every command runs through.
/// What:
///     `ProgramRunner` is the trait a runner implements to run steps and host queries.
/// Why:
///     The whole-run step set is generic in `Runner: ProgramRunner` so tests pass a recording stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the resolved guest backend record.
/// What:
///     `GuestBackend` names the backend,
///     its `mvm` argument words and its hostname rule.
/// Why:
///     The whole-run step set holds the resolved backend to run its recipe steps and work step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackend } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
/// Import the guest facts record the recipe helper takes.
/// What:
///     `GuestFacts` holds the guest's name and log folder.
/// Why:
///     `run_recipe_step` builds one from the guest the lifecycle passes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
/// Import the chosen guest name and log folder record.
/// What:
///     `GuestChosen` holds the guest's name and its log folder.
/// Why:
///     Each step method of the set takes one to name its guest and find its logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the typed refusal the lifecycle and steps carry.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     Each step method answers it,
///     and the whole-run function returns the lifecycle's refusal unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError('mvm exec exited 1; see guest-crate-build.log');
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the record of which guests already had their shared folder prepared.
/// What:
///     `PreparedGuests` remembers each guest name whose shared folder was already made.
/// Why:
///     The step set owns one for the whole run and passes it to the run step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prepared = new Set<string>();
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;

/// Import this driver's backend record and run step.
/// What:
///     `CheckGuestSettlingBackend` and `run_settling_command` implement work.
/// Why:
///     The work step runs the build and arm in the guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './check_guest_settling_run.ts'
/// ```
use crate::check_guest_settling_backend::CheckGuestSettlingBackend;
/// Import the driver's run step.
/// What:
///     `run_settling_command` pushes the snapshot,
///     builds and runs the settling command inside the guest and judges its log.
/// Why:
///     The step set's `work` method calls it inside the prepared guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runSettlingCommand } from './check-guest-settling-run.ts';
/// ```
use crate::check_guest_settling_run::run_settling_command;

/// Import `Path` for the snapshot root.
/// What:
///     `Path` borrows the package root passed through to the run step.
/// Why:
///     The snapshot push reads the wrapper crates below that root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const packageRoot = resolve(import.meta.dirname, '../../..');
/// ```
use std::path::Path;

/// The label the shared whole-run reporter prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// label: 'git-policy settling-command guest'
/// ```
pub const WHOLE_RUN_LABEL: &str = "git-policy settling-command guest";

/// What:
///  The four steps of one settling-command whole run.
///  The struct holds the runner,
///  backend,
///  package root,
///  extra recipe words
///  and shared-folder preparation state across the four steps.
/// Why:
///  The shared lifecycle drives create,
///  prepare,
///  work and destroy in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ...recipeSteps, work: run }
/// ```
struct CheckGuestSettlingWholeRunSteps<'run, Runner: ProgramRunner> {
    /// The injected program runner.
    runner: &'run mut Runner,
    /// The resolved backend record.
    backend: &'run GuestBackend,
    /// The backend words and guest hostname.
    backend_record: &'run CheckGuestSettlingBackend,
    /// The package root whose snapshot the run pushes.
    package_root: &'run Path,
    /// Extra recipe option words for create,
    /// prepare and destroy.
    extra_arguments: &'run [String],
    /// Shared-folder preparation state kept across the run.
    prepared: PreparedGuests,
}

/// What:
///     `impl<'run, Runner: ProgramRunner> CheckGuestSettlingWholeRunSteps<'run, Runner>` gives the step set its one helper
///     `run_recipe_step`,
///     which converts the chosen guest to `GuestFacts` and runs the named create,
///     prepare or destroy recipe step with the extra option words.
/// Why:
///     The create,
///     prepare and destroy steps all run through that one recipe binding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CheckGuestSettlingWholeRunSteps { runRecipeStep(word, chosen) {} }
/// ```
impl<'run, Runner: ProgramRunner> CheckGuestSettlingWholeRunSteps<'run, Runner> {
    /// Run one recipe step for the chosen guest.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await recipeSteps[word]({ chosen });
    /// ```
    fn run_recipe_step(
        &mut self,
        word: &str,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // Convert the chosen guest to the facts record the recipe helper reads.
        // Why: The recipe step names the guest and log folder only.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const facts = { name: chosen.name, logDir: chosen.logDir };
        // ```
        let facts: GuestFacts = GuestFacts {
            name: chosen.name.clone(),
            log_dir: chosen.log_dir.clone(),
        };
        return recipe(
            self.runner,
            &facts,
            word,
            self.extra_arguments,
            self.backend,
        );
    }
}

/// What:
///     `impl<Runner: ProgramRunner> GuestRunStepSet for CheckGuestSettlingWholeRunSteps<'_, Runner>` supplies the four steps
///     the whole-run lifecycle calls:
///     create,
///     prepare and destroy through `run_recipe_step`,
///     and `work` through the driver's run step.
/// Why:
///     `run_whole_settling` runs those four in order and destroys the guest after a refused preparation or work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const steps = { create, prepare, work: run, destroy };
/// ```
impl<Runner: ProgramRunner> GuestRunStepSet for CheckGuestSettlingWholeRunSteps<'_, Runner> {
    /// Run the recipe's create step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await recipeSteps.create({ chosen });
    /// ```
    fn create(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // Delegate create to the shared recipe helper.
        // Why: The recipe owns guest creation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await recipeSteps.create({ chosen });
        // ```
        return self.run_recipe_step("create", chosen);
    }

    /// Run the recipe's prepare step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await recipeSteps.prepare({ chosen });
    /// ```
    fn prepare(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // Delegate prepare to the shared recipe helper.
        // Why: The recipe installs OpenZFS, Rust and nextest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await recipeSteps.prepare({ chosen });
        // ```
        return self.run_recipe_step("prepare", chosen);
    }

    /// Run the driver's own arm work step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await run({ chosen });
    /// ```
    fn work(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // Run the build and arm against the prepared guest.
        // Why: This is the driver's own work inside the shared lifecycle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await run({ chosen });
        // ```
        return run_settling_command(
            self.runner,
            self.backend,
            self.backend_record,
            chosen,
            self.package_root,
            &mut self.prepared,
        );
    }

    /// Run the recipe's destroy step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await recipeSteps.destroy({ chosen });
    /// ```
    fn destroy(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // Delegate destroy to the shared recipe helper.
        // Why: Destruction runs even after a refused work step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await recipeSteps.destroy({ chosen });
        // ```
        return self.run_recipe_step("destroy", chosen);
    }
}

/// Create,
/// prepare,
/// run the arm and destroy one throwaway guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await all({ chosen });
/// ```
pub fn run_whole_settling<
    Runner: ProgramRunner,
    Reporter: GuestRunReporter,
>(
    runner: &mut Runner,
    backend: &GuestBackend,
    backend_record: &CheckGuestSettlingBackend,
    chosen: &GuestChosen,
    package_root: &Path,
    keep_guest: bool,
    extra_arguments: &[String],
    reporter: &mut Reporter,
) -> Result<(), GuestScriptRefusal> {
    // Build the four-step set with fresh shared-folder preparation state.
    // Why: The shared lifecycle runs the steps in order and destroys last.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runWholeGuestRun({ label, chosen, keepGuest, steps });
    // ```
    let mut steps: CheckGuestSettlingWholeRunSteps<'_, Runner> =
        CheckGuestSettlingWholeRunSteps {
            runner,
            backend,
            backend_record,
            package_root,
            extra_arguments,
            prepared: PreparedGuests::new(),
        };
    return run_whole_guest_run(
        WHOLE_RUN_LABEL,
        chosen,
        keep_guest,
        &mut steps,
        reporter,
    );
}
