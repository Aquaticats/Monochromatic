//! What:
//!  The propagation guest driver's four-step whole-run lifecycle.
//! Why:
//!  The TypeScript driver creates,
//!  prepares,
//!  builds and runs,
//!  then destroys one guest,
//!  keeping the shared destroy and multiple-failure rules.

/// Import the resolved backend target record.
/// What:
///     `AdoptionGuestTarget` pairs a `GuestBackend` with the guest-name words and hostname rule.
/// Why:
///     The step set stores one target and hands it to the recipe,
///     build and arm steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AdoptionGuestTarget } from './adoption-guest-backend.ts';
/// ```
use crate::check_guest_adoption_backend::AdoptionGuestTarget;
/// Import the label the whole run prints under.
/// What:
///     `RUN_LABEL` is `git-policy propagation guest`,
///     the prefix of the keep and failure lines the lifecycle prints.
/// Why:
///     `all` passes it to `run_whole_guest_run` so those lines name this driver.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RUN_LABEL } from './check-guest-propagation-fixture.ts';
/// ```
use crate::check_guest_propagation_fixture::RUN_LABEL;
/// Import the two guest work operations the `work` step runs.
/// What:
///     `build_in_guest` pushes the snapshot and builds the crate's library tests detached;
///     `run_arm` runs the arm detached,
///     pulls its log and requires its markers.
/// Why:
///     The step set's `work` method runs the first and then the second inside the prepared guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildInGuest, runArm } from './check-guest-propagation-guest-work.ts';
/// ```
use crate::check_guest_propagation_guest_work::{
    build_in_guest,
    run_arm,
};
/// Import the shared recipe step runner.
/// What:
///     `recipe(runner, facts, step, extraWords, backend)` runs one ZFS guest recipe step.
/// Why:
///     The step set's create,
///     prepare and destroy methods each run the recipe through it.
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
///     The step set and `all` are generic in `Runner: ProgramRunner` so tests pass a recording stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the shared whole-run lifecycle and its two traits.
/// What:
///     `GuestRunReporter` receives whole-run events such as a kept guest;
///     `GuestRunStepSet` supplies create,
///     prepare,
///     `work` and destroy;
///     `run_whole_guest_run` runs those four in order under a label.
/// Why:
///     `all` hands the run to that lifecycle with the driver's step set,
///     so destruction after a failed preparation or arm is the shared behaviour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runWholeGuestRun, type GuestRunReporter, type GuestRunStepSet } from './mvm-guest-whole-run.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_whole_run::{
    GuestRunReporter,
    GuestRunStepSet,
    run_whole_guest_run,
};
/// Import the guest facts record the recipe step takes.
/// What:
///     `GuestFacts` holds the guest's name and log folder.
/// Why:
///     Each recipe call in the step set copies one from the guest the lifecycle passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = { name: chosen.name, logDir: chosen.logDir };
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
/// Import the shared parsed driver options record.
/// What:
///     `GuestDriverOptions` holds the parsed step,
///     guest name,
///     log folder and `--keep-guest` flag.
/// Why:
///     `all` reads the guest name,
///     log folder and keep flag from the options record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestDriverOptions = { step: string; name: string; logDir: string; keepGuest: boolean };
/// ```
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
/// Import the chosen guest name and log folder record.
/// What:
///     `GuestChosen` holds the guest's name and its log folder.
/// Why:
///     `all` builds one from the options and the lifecycle passes it to each step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = { name: options.name, logDir: options.logDir };
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the typed refusal the lifecycle and recipe carry.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     Each step method of the set answers it,
///     and the `all` function returns the lifecycle's refusal unchanged.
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
///     The step set holds a borrowed preparation state and passes it to the build and arm steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prepared = new Set<string>();
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
/// Import the borrowed filesystem path type.
/// What:
///     `Path` is a borrowed filesystem path,
///     whose owned sibling is `PathBuf`;
///     the step set borrows the package root from the caller of `all`.
/// Why:
///     The package root is only read to push the snapshot in the `work` step,
///     so it is borrowed for the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const packageRoot = resolve(import.meta.dirname, '../../..');
/// ```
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

/// What:
///     `impl<Runner: ProgramRunner> GuestRunStepSet for PropagationRunSteps<'_, Runner>` supplies the four steps the
///     whole-run lifecycle calls:
///     create and prepare through the shared recipe,
///     `work` running the guest build and then the arm,
///     and destroy through the recipe so the guest goes even after a failed work step.
/// Why:
///     The shared lifecycle runs those four in order over the step set's runner,
///     target,
///     preparation state and package root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const steps = { create, prepare, work: buildAndRun, destroy };
/// ```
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
