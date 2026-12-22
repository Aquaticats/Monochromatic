//! What:
//!  The propagation guest driver's four-step whole-run lifecycle.
//! Why:
//!  The TypeScript driver creates,
//!  prepares,
//!  builds and runs,
//!  then destroys one guest,
//!  keeping the shared destroy and multiple-failure rules.

use crate::check_guest_adoption_backend::AdoptionGuestTarget;
use crate::check_guest_propagation_fixture::RUN_LABEL;
use crate::check_guest_propagation_guest_work::{
    build_in_guest,
    run_arm,
};
use git_policy_cli_container_tests::guest_execution_host_command::recipe;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_execution_whole_run::{
    GuestRunReporter,
    GuestRunStepSet,
    run_whole_guest_run,
};
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use std::path::Path;

/// The four steps of the propagation driver's whole run.
struct PropagationRunSteps<'run, Runner: ProgramRunner> {
    /// The program runner shared by every step.
    runner: &'run mut Runner,
    /// The shared-folder preparation state.
    prepared: &'run mut PreparedGuests,
    /// The resolved backend and its script words.
    target: &'run AdoptionGuestTarget,
    /// The package tree the snapshot reads.
    package_root: &'run Path,
}

impl<Runner: ProgramRunner> GuestRunStepSet for PropagationRunSteps<'_, Runner> {
    /// Create the guest with the recipe's create step.
    fn create(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // Copy the chosen facts for the shared recipe binding.
        // Why: Recipe requests own their name and log folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const facts = { name: chosen.name, logDir: chosen.logDir };
        // ```
        let facts: GuestFacts = GuestFacts {
            name: chosen.name.clone(),
            log_dir: chosen.log_dir.clone(),
        };
        // Run the recipe's create step visibly.
        // Why: The recipe owns the guest's creation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await recipe({ chosen, step: 'create' });
        // ```
        return recipe(self.runner, &facts, "create", &[], &self.target.backend);
    }

    /// Prepare the guest with the recipe's prepare step.
    fn prepare(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // Copy the chosen facts for the shared recipe binding.
        // Why: Recipe requests own their name and log folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const facts = { name: chosen.name, logDir: chosen.logDir };
        // ```
        let facts: GuestFacts = GuestFacts {
            name: chosen.name.clone(),
            log_dir: chosen.log_dir.clone(),
        };
        // Run the recipe's prepare step visibly.
        // Why: The recipe owns OpenZFS and the Rust toolchain in the guest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await recipe({ chosen, step: 'prepare' });
        // ```
        return recipe(self.runner, &facts, "prepare", &[], &self.target.backend);
    }

    /// Build the crate and run the arm inside the prepared guest.
    fn work(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // Build the guest crate first.
        // Why: The arm's test binary must exist before the arm script runs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await build(chosen);
        // ```
        build_in_guest(
            self.runner,
            self.prepared,
            self.target,
            chosen,
            self.package_root,
        )?;
        // Run the arm and judge its markers.
        // Why: A build that passed is followed by the arm the run measures.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await run(chosen);
        // ```
        return run_arm(self.runner, self.prepared, self.target, chosen);
    }

    /// Destroy the guest with the recipe's destroy step.
    fn destroy(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // Copy the chosen facts for the shared recipe binding.
        // Why: Recipe requests own their name and log folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const facts = { name: chosen.name, logDir: chosen.logDir };
        // ```
        let facts: GuestFacts = GuestFacts {
            name: chosen.name.clone(),
            log_dir: chosen.log_dir.clone(),
        };
        // Run the recipe's destroy step visibly.
        // Why: The guest goes even when the work refused.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await recipe({ chosen, step: 'destroy' });
        // ```
        return recipe(self.runner, &facts, "destroy", &[], &self.target.backend);
    }
}

/// Create,
/// prepare,
/// build and run,
/// then destroy one throwaway guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runWholeGuestRun({ label: 'git-policy propagation guest', chosen, keepGuest: chosen.keepGuest, steps });
/// ```
pub fn all<Runner: ProgramRunner, Reporter: GuestRunReporter>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    target: &AdoptionGuestTarget,
    package_root: &Path,
    options: &GuestDriverOptions,
    reporter: &mut Reporter,
) -> Result<(), GuestScriptRefusal> {
    // Build the smaller chosen guest record.
    // Why: The whole-run lifecycle takes guest facts rather than options.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chosen = { name: options.name, logDir: options.logDir };
    // ```
    let chosen: GuestChosen = GuestChosen {
        name: options.name.clone(),
        log_dir: options.log_dir.clone(),
    };
    // Build the four-step set with the chosen package tree.
    // Why: The work step pushes the snapshot from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const steps = { create, prepare, work: buildAndRun, destroy };
    // ```
    let mut steps: PropagationRunSteps<'_, Runner> = PropagationRunSteps {
        runner,
        prepared,
        target,
        package_root,
    };
    // Run the shared whole-run lifecycle.
    // Why: Destruction and multiple-failure reporting follow the shared rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runWholeGuestRun({ label: RUN_LABEL, chosen, keepGuest: options.keepGuest, steps });
    // ```
    return run_whole_guest_run(RUN_LABEL, &chosen, options.keep_guest, &mut steps, reporter);
}
