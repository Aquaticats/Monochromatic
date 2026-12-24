//! What the ZFS step 21 guest driver does for each step word.
//! Why:
//!  `zfs-step-21-guest.ts` maps seven words to recipe steps,
//!  the tool install,
//!  the archive build,
//!  the pool and arms run,
//!  and the whole lifecycle.
//!  This module keeps that order and the exact refusals over the shared runner seam.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const steps = new Map([['create', create], ['prepare', prepare], ['tools', tools], ['build', build], ['run', run], ['destroy', destroy], ['all', all]]);
//! ```

/// Import the driver's names,
/// bounds and default steps.
/// What:
///  The constants module owns the script variable names and timeout values (sibling local copies could drift).
/// Why:
///  The driver and its tests share one list of markers and bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fixture from './step-21-arms/step-21-fixture.ts';
/// ```
use crate::check_guest_zfs_step_21_arm_steps::{
    build_in_guest,
    install_tools,
    run_the_pool_and_arms,
};
/// What:
///  `DRIVER_LABEL` is the fixed subject label the whole-run reporter prints,
///  and `is_known_step` says whether one word names a step this driver runs.
///  Its sibling `STEP_WORDS` in the same module lists those seven words in the refusal's order.
/// Why:
///  `run_selected_step` below refuses an unknown word through `is_known_step`,
///  and its `all` branch hands the label to the shared lifecycle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DRIVER_LABEL, is_known_step } from './check-guest-zfs-step-21-constants.ts';
/// ```
use crate::check_guest_zfs_step_21_constants::{
    DRIVER_LABEL,
    is_known_step,
};
/// What:
///  `recipe` runs one step of the ZFS binding's guest recipe,
///  such as `create`,
///  `prepare` or `destroy`,
///  with the guest facts and the backend.
///  Its sibling `host` in the same module runs an arbitrary logged host command.
/// Why:
///  `run_recipe_step` below wraps it for one step with no extra argument words,
///  and the run steps call that wrapper for their three recipe steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recipe } from '@monochromatic-dev/git-policy-cli-container-tests/guest-execution-host-command';
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::recipe;
/// What:
///  `ProgramRunner` is the injectable runner that starts one program with an argument array and answers how it ended.
///  Its sibling in the same module is the production implementation over the shared program supervisor.
/// Why:
///  every step function below and the `Step21RunSteps` set are generic over it,
///  so a test can run the whole driver without starting `mvm`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '@monochromatic-dev/git-policy-cli-container-tests/guest-execution-program-runner';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// What:
///  `GuestRunStepSet` is the trait naming the four steps of a whole run:
///  `create`,
///  `prepare`,
///  `work` and `destroy`.
///  `run_whole_guest_run` owns the lifecycle that calls those four in that order,
///  and `GuestRunReporter` is where it reports that it kept its guest for inspection,
///  that creation refused or that destruction refused.
/// Why:
///  the `Step21RunSteps` struct below implements the trait,
///  and the `all` branch of `run_selected_step` hands that struct to the lifecycle function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestRunReporter, GuestRunStepSet } from '@monochromatic-dev/git-policy-cli-container-tests/guest-execution-whole-run';
/// import { runWholeGuestRun } from '@monochromatic-dev/git-policy-cli-container-tests/guest-execution-whole-run';
/// ```
use git_policy_cli_container_tests::guest_execution_whole_run::{
    GuestRunReporter,
    GuestRunStepSet,
    run_whole_guest_run,
};
/// What:
///  `GuestBackend` is one backend record:
///  the backend kind,
///  its `mvm` argument words,
///  its hostname form,
///  root words and shared folder.
///  Its sibling `GuestScriptBackendWords` in another module is the narrower words record.
/// Why:
///  every recipe step and every arm this module dispatches to takes the resolved backend,
///  which the selected command carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackend } from '@monochromatic-dev/git-policy-cli-container-tests/guest-options-backend';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
/// What:
///  `FOLDER_MODE` is the owner-only permission mode `0o700` that a driver's folders get,
///  so no other account may list the guest logs inside.
///  Its sibling `LOG_FILE_MODE` in the same module is the `0o600` mode of one file.
/// Why:
///  `ensure_log_folder` below creates the run's log folder at this mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FOLDER_MODE } from '@monochromatic-dev/git-policy-cli-container-tests/guest-options-bounds';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::FOLDER_MODE;
/// What:
///  `GuestFacts` is the guest's `mvm` name and its host log folder as one small record.
///  Its sibling `GuestChosen` carries the same two values inside the chosen-run record.
/// Why:
///  `run_recipe_step` below builds this narrower record for the shared `recipe` helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts } from '@monochromatic-dev/git-policy-cli-container-tests/guest-options-guest-facts';
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
/// What:
///  `GuestDriverOptions` is the parsed step and shared flags every guest driver reads:
///  the step word,
///  the guest name,
///  the log folder and the keep-guest flag.
///  Its sibling `Step21CommandSelection` in another module wraps it with the chosen guest and the backend.
/// Why:
///  `run_selected_step` below reads the step word and log folder from these options
///  and passes them to the `all` lifecycle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestDriverOptions } from '@monochromatic-dev/git-policy-cli-container-tests/guest-options-options';
/// ```
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
/// What:
///  `GuestChosen` is the host-side identity of one guest run:
///  the guest name it drives and the folder its host logs land in.
///  Its sibling `GuestFacts` is the same pair under a narrower name.
/// Why:
///  every step function below takes that record,
///  and the dispatch builds it once from the options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-chosen-run';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// What:
///  `GuestScriptRefusal` is the one failure type of a guest script step:
///  the sentence it carries and which error class it stands for,
///  `GuestDriverError` or a plain `Error`.
///  Its sibling `GuestScriptRefusalKind` names those two classes alone.
/// Why:
///  every function in this module answers this failure type,
///  and the unknown-step refusal uses its plain kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestScriptRefusal } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-refusal';
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// What:
///  `PreparedGuests` records the guests a process has already prepared its shared folder for,
///  so the folder-making command runs once per guest name.
/// Why:
///  the `all` run keeps one record in its run steps,
///  while a single `tools` or `build` step below starts from a new one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PreparedGuests } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-shared-folder';
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
/// What:
///  `DirBuilder` builds a directory one call at a time,
///  and its sibling `std::fs::create_dir_all` makes the path but takes no mode.
/// Why:
///  `ensure_log_folder` below builds the run's log folder through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(dir, { recursive: true, mode: 0o700 });
/// ```
use std::fs::DirBuilder;
/// What:
///  `DirBuilderExt` is the Unix-only trait that adds `mode` to `DirBuilder`,
///  so a folder is created with its final permission bits.
///  Its sibling on the builder is `recursive`,
///  which only says whether missing parents are made.
/// Why:
///  `ensure_log_folder` below sets `FOLDER_MODE` at creation time in the same call
///  that makes the folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(dir, { recursive: true, mode: 0o700 });
/// ```
use std::os::unix::fs::DirBuilderExt;
/// What:
///  `Path` is a borrowed filesystem path slice.
///  Its sibling `PathBuf` owns and grows a path,
///  and `&str` is plain text with no path rules.
/// Why:
///  the package folder and provider records folder are borrowed from the caller for
///  the snapshot push and the backend word lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string; // TS has no separate path type
/// ```
use std::path::Path;

/// The refusal for a step word the driver does not know.
/// What:
///  `unknown_step_refusal` builds the plain Error sentence (sibling `GuestDriverError` would change the class).
/// Why:
///  The TypeScript driver throws a plain Error naming every known word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(`unknown step '${step}'; use create, prepare, tools, build, run, destroy or all`);
/// ```
pub fn unknown_step_refusal(step: &str) -> GuestScriptRefusal {
    // Build the exact sentence with the unknown word.
    // Why: A caller reads which word was refused and all valid words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new Error(`unknown step '${step}'; use create, prepare, tools, build, run, destroy or all`);
    // ```
    return GuestScriptRefusal::plain(format!(
        "unknown step '{step}'; use create, prepare, tools, build, run, destroy or all"
    ));
}

/// Run one guest recipe step through the shared visible step helper.
/// What:
///  `run_recipe_step` builds the recipe request for `step` and refuses a nonzero status.
/// Why:
///  Create,
///  prepare and destroy all delegate to the ZFS binding's recipe driver.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recipe({ chosen, step });
/// ```
pub fn run_recipe_step<Runner: ProgramRunner>(
    runner: &mut Runner,
    backend: &GuestBackend,
    chosen: &GuestChosen,
    step: &str,
) -> Result<(), GuestScriptRefusal> {
    // Convert the chosen guest record into the recipe's guest facts record.
    // Why: The shared recipe helper takes the smaller facts type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const facts = { name: chosen.name, logDir: chosen.logDir };
    // ```
    let facts: GuestFacts = GuestFacts {
        name: chosen.name.clone(),
        log_dir: chosen.log_dir.clone(),
    };
    // Delegate the recipe command and its failure sentence to the shared helper.
    // Why: The argument order and `the guest recipe's ... step exited ...` text stay shared.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await recipe({ chosen: facts, step, backend });
    // ```
    return recipe(runner, &facts, step, &[], backend);
}

/// The four-step set the whole `all` run executes.
/// What:
///  `Step21RunSteps` holds the runner,
///  backend,
///  shared prepared-folder state and package root for one lifecycle.
/// Why:
///  `run_whole_guest_run` calls create,
///  prepare,
///  work and destroy through this typed trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const steps = { create, prepare, work: theToolsTheBuildAndTheArms, destroy };
/// ```
struct Step21RunSteps<'runner, Runner: ProgramRunner> {
    /// The injectable process seam for every step command.
    runner: &'runner mut Runner,
    /// The selected backend record.
    backend: &'runner GuestBackend,
    /// The shared-folder state prepared once for tools,
    /// build and run in this process.
    prepared: PreparedGuests,
    /// The package folder the checkout snapshot copies from.
    package_root: &'runner Path,
    /// The folder holding virtual provider records.
    provider_records_directory: &'runner Path,
}

/// What:
///  This `impl` block makes `Step21RunSteps` a `GuestRunStepSet`:
///  `create`,
///  `prepare` and `destroy` call the recipe steps,
///  and `work` runs the tool install,
///  the guest build and the pool and arms in order,
///  sharing one prepared-folder state.
/// Why:
///  the shared lifecycle owns the order and the destroy-on-failure rule,
///  so this module only says what the four steps do for the step 21 guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const steps: GuestRunStepSet = {
///   create: (chosen) => runRecipeStep(chosen, 'create'),
///   prepare: (chosen) => runRecipeStep(chosen, 'prepare'),
///   work: async (chosen) => { await installTools(chosen); await buildInGuest(chosen); await runThePoolAndArms(chosen); },
///   destroy: (chosen) => runRecipeStep(chosen, 'destroy'),
/// };
/// ```
impl<'runner, Runner: ProgramRunner> GuestRunStepSet for Step21RunSteps<'runner, Runner> {
    /// Run the create recipe step.
    /// What:
    ///  `create` calls the shared recipe step named `create`.
    /// Why:
    ///  Only this step's refusal leaves the run no guest to destroy.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await recipe({ chosen, step: 'create' });
    /// ```
    fn create(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // Delegate the create word to the shared recipe helper.
        // Why: The recipe owns guest creation and its failure sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await create(chosen);
        // ```
        return run_recipe_step(&mut *self.runner, self.backend, chosen, "create");
    }

    /// Run the prepare recipe step.
    /// What:
    ///  `prepare` calls the shared recipe step named `prepare`.
    /// Why:
    ///  The guest receives OpenZFS and the Rust toolchain here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await recipe({ chosen, step: 'prepare' });
    /// ```
    fn prepare(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // Delegate the prepare word to the shared recipe helper.
        // Why: The recipe owns OpenZFS and toolchain preparation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await prepare(chosen);
        // ```
        return run_recipe_step(&mut *self.runner, self.backend, chosen, "prepare");
    }

    /// Run tools,
    /// build and run in order.
    /// What:
    ///  `work` shares one prepared-folder state across the three steps.
    /// Why:
    ///  One `all` run makes the shared folder once even when it pushes several scripts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await tools(chosen); await build(chosen); await run(chosen);
    /// ```
    fn work(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // Install the guest tools first.
        // Why: The build and arms need the prepared Node and pnpm tools.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await tools(chosen);
        // ```
        install_tools(
            &mut *self.runner,
            &mut self.prepared,
            self.backend,
            chosen,
            self.provider_records_directory,
        )?;
        // Build the test target inside the guest.
        // Why: The arms run the target built from this checkout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await build(chosen);
        // ```
        build_in_guest(
            &mut *self.runner,
            &mut self.prepared,
            self.backend,
            chosen,
            self.package_root,
            self.provider_records_directory,
        )?;
        // Lay the pool and run the arms.
        // Why: The guest's own pool is ready only in this throwaway guest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await run(chosen);
        // ```
        run_the_pool_and_arms(
            &mut *self.runner,
            &mut self.prepared,
            self.backend,
            chosen,
            self.provider_records_directory,
        )?;
        // Report work success after the arms passed their markers.
        // Why: The lifecycle then destroys the guest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    /// Run the destroy recipe step.
    /// What:
    ///  `destroy` calls the shared recipe step named `destroy`.
    /// Why:
    ///  The lifecycle destroys the guest after a normal run or a refused work step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await recipe({ chosen, step: 'destroy' });
    /// ```
    fn destroy(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // Delegate the destroy word to the shared recipe helper.
        // Why: The recipe owns guest destruction.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await destroy(chosen);
        // ```
        return run_recipe_step(&mut *self.runner, self.backend, chosen, "destroy");
    }
}

/// Make the run's log folder with the captured owner-only mode.
/// What:
///  `ensure_log_folder` creates `log_dir` recursively at mode 0700 and returns a plain Error on failure.
/// Why:
///  The TypeScript driver creates this folder after validating the step word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(chosen.logDir, { recursive: true, mode: 0o700 });
/// ```
pub fn ensure_log_folder(log_dir: &str) -> Result<(), GuestScriptRefusal> {
    // Create the folder recursively with mode 0700.
    // Why: Logs and pulled guest output stay readable by their owner alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(logDir, { recursive: true, mode: FOLDER_MODE });
    // ```
    return DirBuilder::new()
        .recursive(true)
        .mode(FOLDER_MODE)
        .create(log_dir)
        .map_err(|error| return GuestScriptRefusal::plain(error.to_string()));
}

/// Run one selected driver step word.
/// What:
///  `run_selected_step` validates the step,
///  creates the log folder,
///  and dispatches create,
///  prepare,
///  tools,
///  build,
///  run,
///  destroy or all through the injectable runner and reporter.
///  The options,
///  backend and paths are borrowed;
/// the runner and reporter are mutably borrowed.
/// Why:
///  The binary and the captured case tests share one complete driver dispatch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const step = steps.get(chosen.step);
/// if (step === undefined) throw new Error(`unknown step '${chosen.step}'; ...`);
/// await mkdir(chosen.logDir, { recursive: true, mode: 0o700 });
/// await step(chosen);
/// ```
#[allow(clippy::too_many_arguments)]
pub fn run_selected_step<Runner: ProgramRunner, Reporter: GuestRunReporter>(
    options: &GuestDriverOptions,
    backend: &GuestBackend,
    package_root: &Path,
    provider_records_directory: &Path,
    runner: &mut Runner,
    reporter: &mut Reporter,
) -> Result<(), GuestScriptRefusal> {
    // Check the step word before making any folder.
    // Why: The TypeScript driver looks the step up before `mkdir`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const step = steps.get(chosen.step);
    // if (step === undefined) throw new Error(...);
    // ```
    if !is_known_step(options.step.as_str()) {
        // Return the captured unknown-step refusal.
        // Why: No folder or command should be made for an unknown word.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`unknown step '${chosen.step}'; use create, prepare, tools, build, run, destroy or all`);
        // ```
        return Err(unknown_step_refusal(options.step.as_str()));
    }
    // Create the run's log folder after the step check.
    // Why: Every valid step writes its logs there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(chosen.logDir, { recursive: true, mode: 0o700 });
    // ```
    ensure_log_folder(options.log_dir.as_str())?;
    // Convert the shared options into the chosen guest record.
    // Why: Every step helper names the guest and log folder through it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chosen = { name: options.name, logDir: options.logDir };
    // ```
    let chosen: GuestChosen = GuestChosen {
        name: options.name.clone(),
        log_dir: options.log_dir.clone(),
    };
    // Dispatch on the validated step word.
    // Why: Each word is one driver operation over the same runner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await steps.get(chosen.step)(chosen);
    // ```
    match options.step.as_str() {
        // Create only makes the guest.
        // Why: Its refusal leaves no guest to destroy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'create': await create(chosen);
        // ```
        "create" => return run_recipe_step(runner, backend, &chosen, "create"),
        // Prepare installs OpenZFS and the Rust toolchain.
        // Why: The build needs the prepared toolchain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'prepare': await prepare(chosen);
        // ```
        "prepare" => return run_recipe_step(runner, backend, &chosen, "prepare"),
        // Tools installs Node and pnpm in the guest.
        // Why: The pnpm arm needs a real pnpm.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'tools': await installTheTools({ chosen });
        // ```
        "tools" => {
            // A single tools step starts with no prepared shared folder.
            // Why: Only the `all` lifecycle carries preparation across steps.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await tools(chosen);
            // ```
            let mut prepared: PreparedGuests = PreparedGuests::new();
            return install_tools(
                runner,
                &mut prepared,
                backend,
                &chosen,
                provider_records_directory,
            );
        }
        // Build pushes the snapshot and compiles the test target.
        // Why: The arms run the guest's built binary.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'build': await buildInGuest({ chosen });
        // ```
        "build" => {
            // A single build step starts with no prepared shared folder.
            // Why: Each invocation is its own driver process.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await build(chosen);
            // ```
            let mut prepared: PreparedGuests = PreparedGuests::new();
            return build_in_guest(
                runner,
                &mut prepared,
                backend,
                &chosen,
                package_root,
                provider_records_directory,
            );
        }
        // Run lays the pool and runs the arms.
        // Why: The arms add worktrees only in the throwaway guest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'run': await run(chosen);
        // ```
        "run" => {
            // One run step shares prepared state between pool and arms.
            // Why: Its shared folder is made once for both script starts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await layThePool({ chosen }); await runTheArms({ chosen });
            // ```
            let mut prepared: PreparedGuests = PreparedGuests::new();
            run_the_pool_and_arms(
                runner,
                &mut prepared,
                backend,
                &chosen,
                provider_records_directory,
            )?;
            return Ok(());
        }
        // Destroy takes the guest away.
        // Why: A standalone destroy step removes a kept guest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'destroy': await destroy(chosen);
        // ```
        "destroy" => return run_recipe_step(runner, backend, &chosen, "destroy"),
        // All runs create,
        // prepare,
        // tools,
        // build,
        // run and destroy in order.
        // Why: The lifecycle destroys the guest even after a refused work step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'all': await all(chosen);
        // ```
        "all" => {
            // Build the four-step set over the shared lifecycle trait.
            // Why: The shared lifecycle owns order,
            // keep-guest output and refusal handling.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const steps = { create: createTheGuest, prepare: prepareTheGuest, work: theToolsTheBuildAndTheArms, destroy: destroyTheGuest };
            // ```
            let mut steps = Step21RunSteps {
                runner,
                backend,
                prepared: PreparedGuests::new(),
                package_root,
                provider_records_directory,
            };
            // Run the whole lifecycle with the TypeScript's fixed keep-guest false.
            // Why: zfs-step-21-guest.ts passes keepGuest false and ignores --keep-guest.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await runWholeGuestRun({ label: 'git-policy step 21 guest', chosen, keepGuest: false, steps });
            // ```
            return run_whole_guest_run(DRIVER_LABEL, &chosen, false, &mut steps, reporter);
        }
        // Every other word was rejected above.
        // Why: The fixed step list and this match must stay in step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('unreachable');
        // ```
        _ => {
            // Return the unknown-step refusal as a defensive branch.
            // Why: An unreachable branch still reports through the shared refusal type.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(...);
            // ```
            return Err(unknown_step_refusal(options.step.as_str()));
        }
    }
}
