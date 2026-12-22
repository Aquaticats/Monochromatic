//! What:
//!  The settling-command driver's whole-run step set:
//!  create,
//!  prepare,
//!  run the arm and destroy,
//!  in the shared whole-run order.
//! Why:
//!  The TypeScript driver spreads the recipe steps into the shared whole-run
//!  helper and supplies its own run step.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await runWholeGuestRun({ label: 'git-policy settling-command guest', chosen, keepGuest, steps: { ...recipeSteps, work: run } });
//! ```

/// Import the shared whole-run lifecycle and its traits.
/// What:
///     `GuestRunStepSet`,
/// `GuestRunReporter` and `run_whole_guest_run` own
///     step order,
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
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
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
