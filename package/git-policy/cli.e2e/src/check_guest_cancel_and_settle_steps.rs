//! What:
//!  Step validation and dispatch for the guest cancel-and-settle driver.
//! Why:
//!  The TypeScript driver validates the backend and step before making its log folder,
//!  then runs one of five steps.
//!  This module binds the shared lifecycle and command steps to that order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const step = steps.get(options.step);
//! if (step === undefined) throw new GuestDriverError(...);
//! await mkdir(options.logDir, { recursive: true, mode: FOLDER_MODE });
//! await step(options);
//! ```
/// Import the helper that turns chosen options into the guest record the steps read.
///
/// What:
///     `guest_cli_chosen_of` derives the guest name and host log folder pair from the parsed options;
///     its sibling building the pair here would let the two disagree with the shared rule.
/// Why:
///     the dispatch derives the chosen guest from the invocation's options through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestCliChosenOf } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::guest_cli_chosen_of;
/// Import the injectable process boundary the step commands run through.
///
/// What:
///     `ProgramRunner` is the trait whose real implementation starts host processes and whose fake records them;
///     its sibling calling the operating system directly would make the driver untestable without a guest.
/// Why:
///     every step entry point takes a runner and hands it to the commands it starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the whole-run lifecycle pieces a guest `all` run uses.
///
/// What:
///     `GuestRunReporter` is the interface a reporter implements,
///     `GuestRunStepSet` the trait whose create,
///     prepare,
///     work and destroy steps a driver supplies,
///     and `run_whole_guest_run` runs that lifecycle and destroys even after a refused work step;
///     their sibling calling the four steps here would repeat the destroy rule.
/// Why:
///     the driver's `all` step implements those steps and hands them to the shared lifecycle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   GuestRunReporter, GuestRunStepSet, runWholeGuestRun,
/// } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_whole_run::{
    GuestRunReporter,
    GuestRunStepSet,
    run_whole_guest_run,
};
/// Import the resolved backend record this invocation drives.
///
/// What:
///     `GuestBackend` holds the chosen backend's record;
///     its sibling the smaller script words record carries no backend record for the recipe steps.
/// Why:
///     the driver's whole-run steps and dispatch pass the backend record to the recipe steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestBackend } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
/// Import the parsed driver options record.
///
/// What:
///     `GuestDriverOptions` holds the step word,
///     guest name,
///     log folder and keep flag the shared option reader resolved;
///     its sibling the raw command would leave defaults unapplied.
/// Why:
///     validation reads the step and log folder from these options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestDriverOptions } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
/// Import the smaller backend-words record the script helpers consume.
///
/// What:
///     `GuestScriptBackendWords` holds the `mvm` argument words and hostname rule of the chosen backend;
///     its sibling the full `GuestBackend` carries record fields the scripts never read.
/// Why:
///     the driver's whole-run steps read the backend words from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestScriptBackendWords } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
/// Import the record of the guest name and log folder this run chose.
///
/// What:
///     `GuestChosen` holds the guest's name and the folder its host logs go in;
///     its sibling passing the two strings separately would let them drift apart.
/// Why:
///     the step methods receive the chosen guest from the shared lifecycle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestChosen } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the refusal type this driver answers on a failed step or unknown step word.
///
/// What:
///     `GuestScriptRefusal` carries the refusal's class name and its sentence;
///     its sibling a bare `String` would lose the class name captured refusals compare.
/// Why:
///     validation and dispatch answer their refusals in that shared type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestScriptRefusal } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the shared-folder preparation state the run step hands on.
///
/// What:
///     `PreparedGuests` records which guests already have a shared folder so it is made once;
///     its sibling passing a fresh value each step would re-create the folder.
/// Why:
///     the driver's whole-run steps and dispatch hand one state through to the run step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PreparedGuests } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
/// Import the borrowed and owned filesystem path types.
///
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` its owned sibling;
///     their sibling `String` would keep the platform separator in the path text.
/// Why:
///     the dispatch lends the package folder and builds an owned recipe driver path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the resolved invocation record and this driver's log folder maker.
/// What:
///     `DriverInvocation` holds the parsed options,
///     resolved backend and its script words,
///     and `make_log_folder` creates the host log folder with owner-only mode where new;
///     their sibling literals here would drift from the option module.
/// Why:
///     validation and dispatch read the invocation and make its log folder through them.
use crate::check_guest_cancel_and_settle_options::{
    DriverInvocation,
    make_log_folder,
};
/// Import the one ZFS binding recipe step runner.
/// What:
///     `run_recipe_step` runs one guest recipe step visibly and refuses a nonzero exit status;
///     its sibling running the recipe script here would repeat the shared argument words.
/// Why:
///     the driver's create,
///     prepare and destroy steps run through it.
use crate::check_guest_cancel_and_settle_recipe::run_recipe_step;
/// Import the run step's command sequence.
/// What:
///     `run_guest_commands` pushes the snapshot and runs the build and arm scripts inside the guest;
///     its sibling inlining the steps here would repeat the logging and marker checks.
/// Why:
///     the driver's `run` step and its whole-run work step call it.
use crate::check_guest_cancel_and_settle_run::run_guest_commands;
/// Import the resolver of this driver's recipe script path.
/// What:
///     `guest_recipe_driver_path` resolves the binding's recipe driver script under the package folder;
///     its sibling a literal path here would point at the wrong checkout.
/// Why:
///     the dispatch resolves the injected recipe path once from the package folder.
use crate::check_guest_cancel_and_settle_scripts::guest_recipe_driver_path;

/// The label the whole-run reporter uses for this driver.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const label = 'git-policy grammar-commands guest';
/// ```
pub const DRIVER_LABEL: &str = "git-policy grammar-commands guest";

/// Whether a word names one of the driver's five steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// steps.has(step);
/// ```
fn is_known_step(step: &str) -> bool {
    // The order of these names is the order the unknown-step refusal lists them.
    return matches!(step, "create" | "prepare" | "run" | "destroy" | "all");
}

/// The refusal an unknown step word earns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError(`unknown step '${step}'; use ${[...steps.keys()].join(', ')}`);
/// ```
fn unknown_step_refusal(step: &str) -> GuestScriptRefusal {
    // Name the step and every word the driver accepts.
    return GuestScriptRefusal::guest_driver(format!(
        "unknown step '{step}'; use create, prepare, run, destroy, all"
    ));
}

/// Refuse an unknown step and otherwise create the log folder with owner-only mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const step = steps.get(runOptions.step);
/// if (step === undefined) throw new GuestDriverError(...);
/// await mkdir(runOptions.logDir, { recursive: true, mode: FOLDER_MODE });
/// ```
pub fn validate_step_and_make_log_folder(
    options: &GuestDriverOptions,
) -> Result<(), GuestScriptRefusal> {
    // Unknown steps refuse before any log folder is made.
    if !is_known_step(options.step.as_str()) {
        return Err(unknown_step_refusal(options.step.as_str()));
    }
    // Create missing log folder levels with mode 0700.
    return make_log_folder(options.log_dir.as_str());
}

/// The four steps one `all` run performs,
/// backed by the driver's shared command steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const steps = { create: recipeStepOf({ step: 'create' }), prepare: ..., work: run, destroy: ... };
/// ```
struct DriverSteps<'invocation, Runner: ProgramRunner> {
    /// The runner every step command uses.
    runner: &'invocation mut Runner,
    /// The shared folder preparation state for the run step.
    prepared: &'invocation mut PreparedGuests,
    /// The resolved backend record.
    backend: &'invocation GuestBackend,
    /// The backend words the script helpers consume.
    backend_words: &'invocation GuestScriptBackendWords,
    /// The repository package folder that owns the snapshot entries.
    package_root: &'invocation Path,
    /// The guest recipe driver path to start for create and destroy.
    recipe_path: &'invocation Path,
}

/// Give the cancel-and-settle whole-run lifecycle its four steps.
///
/// What:
///     this `impl` block makes `DriverSteps` satisfy `GuestRunStepSet`:
///     `create`,
///     `prepare` and `destroy` run the recipe's own step words,
///     and `work` runs the build and arms inside the guest;
///     its sibling calling the four steps directly would skip the shared destroy-on-refusal rule.
/// Why:
///     the shared whole-run lifecycle calls these steps for the driver's `all` step.
impl<Runner: ProgramRunner> GuestRunStepSet for DriverSteps<'_, Runner> {
    /// Run the recipe's create step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await recipeStepOf({ step: 'create' })({ chosen });
    /// ```
    fn create(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // Run the visible recipe driver with the create step word.
        return run_recipe_step(
            &mut *self.runner,
            chosen,
            "create",
            self.backend,
            self.recipe_path,
        );
    }

    /// Run the recipe's prepare step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await recipeStepOf({ step: 'prepare' })({ chosen });
    /// ```
    fn prepare(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // Run the visible recipe driver with the prepare step word.
        return run_recipe_step(
            &mut *self.runner,
            chosen,
            "prepare",
            self.backend,
            self.recipe_path,
        );
    }

    /// Run the build and arms inside the guest.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await run({ chosen });
    /// ```
    fn work(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // Push the snapshot and run both detached scripts with the shared runner.
        return run_guest_commands(
            &mut *self.runner,
            &mut *self.prepared,
            self.backend,
            self.backend_words,
            chosen,
            self.package_root,
        );
    }

    /// Run the recipe's destroy step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await recipeStepOf({ step: 'destroy' })({ chosen });
    /// ```
    fn destroy(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // Run the visible recipe driver with the destroy step word.
        return run_recipe_step(
            &mut *self.runner,
            chosen,
            "destroy",
            self.backend,
            self.recipe_path,
        );
    }
}

/// Dispatch an already validated step word to its shared command implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await step(runOptions);
/// ```
pub fn dispatch_driver_step<Runner: ProgramRunner, Reporter: GuestRunReporter>(
    invocation: &DriverInvocation,
    package_root: &Path,
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    reporter: &mut Reporter,
) -> Result<(), GuestScriptRefusal> {
    // Derive the chosen guest facts and the injected recipe path once.
    let chosen: GuestChosen = guest_cli_chosen_of(&invocation.options);
    let recipe_path: PathBuf = guest_recipe_driver_path(package_root);
    // Dispatch on the validated step word.
    match invocation.options.step.as_str() {
        "create" => {
            return run_recipe_step(
                runner,
                &chosen,
                "create",
                &invocation.backend,
                recipe_path.as_path(),
            );
        }
        "prepare" => {
            return run_recipe_step(
                runner,
                &chosen,
                "prepare",
                &invocation.backend,
                recipe_path.as_path(),
            );
        }
        "run" => {
            return run_guest_commands(
                runner,
                prepared,
                &invocation.backend,
                &invocation.backend_words,
                &chosen,
                package_root,
            );
        }
        "destroy" => {
            return run_recipe_step(
                runner,
                &chosen,
                "destroy",
                &invocation.backend,
                recipe_path.as_path(),
            );
        }
        "all" => {
            // Run create, prepare, work and destroy through the shared whole-run lifecycle.
            let mut steps: DriverSteps<'_, Runner> = DriverSteps {
                runner,
                prepared,
                backend: &invocation.backend,
                backend_words: &invocation.backend_words,
                package_root,
                recipe_path: recipe_path.as_path(),
            };
            return run_whole_guest_run(
                DRIVER_LABEL,
                &chosen,
                invocation.options.keep_guest,
                &mut steps,
                reporter,
            );
        }
        other => return Err(unknown_step_refusal(other)),
    }
}

/// Validate the step,
/// create the log folder and run the chosen driver step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(runOptions.logDir, { recursive: true, mode: FOLDER_MODE });
/// await step(runOptions);
/// ```
pub fn run_driver<Runner: ProgramRunner, Reporter: GuestRunReporter>(
    invocation: &DriverInvocation,
    package_root: &Path,
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    reporter: &mut Reporter,
) -> Result<(), GuestScriptRefusal> {
    // Keep the TypeScript order: step check and log folder before any command.
    validate_step_and_make_log_folder(&invocation.options)?;
    return dispatch_driver_step(
        invocation,
        package_root,
        runner,
        prepared,
        reporter,
    );
}
