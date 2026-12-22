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
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::guest_cli_chosen_of;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_execution_whole_run::{
    GuestRunReporter,
    GuestRunStepSet,
    run_whole_guest_run,
};
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use std::path::{
    Path,
    PathBuf,
};

use crate::check_guest_cancel_and_settle_options::{
    DriverInvocation,
    make_log_folder,
};
use crate::check_guest_cancel_and_settle_recipe::run_recipe_step;
use crate::check_guest_cancel_and_settle_run::run_guest_commands;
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
