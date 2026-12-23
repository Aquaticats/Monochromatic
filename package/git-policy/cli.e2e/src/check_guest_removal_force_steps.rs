//! What:
//!  The removal-force guest driver's reusable steps:
//!  the recipe step,
//!  the crate build,
//!  the arm run and the whole create-prepare-work-destroy run.
//! Why:
//!  The logic delegates every guest operation to the shared
//!  `git_policy_cli_container_tests` port so the Rust driver keeps the captured command arrays,
//!  logs,
//!  errors and lifecycle while tests inject a typed stand-in runner.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { build, arm, all } from './removal-force-guest.ts';
//! ```

/// Import `RefCell` for borrowing one runner through several shared callbacks.
/// What:
///     `RefCell` allows runtime-checked mutable borrows through shared
///     references (siblings `Cell` cannot hold a mutable reference value).
/// Why:
///     The shared detached-start and pull helpers take several closures that
///     all use the same runner one after another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let runner; // closed over by every helper callback
/// ```
use std::cell::RefCell;

/// Import `Path` and `PathBuf` for the snapshot package root.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one (siblings
///     `String` would lose path handling and `&str` could not own the value).
/// Why:
///     The build step copies the wrapper snapshot from the package root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// ```
use std::path::PathBuf;

/// Import the removed arms' script builders and shared log names.
/// What:
///     `arm_script` and `build_script` build the two guest shell scripts,
///     and `ARM_LOG` and `SKIP_WORD` name the arm log and skip prefix.
/// Why:
///     The build and arm steps write and judge those exact texts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ARM_LOG, SKIP_WORD, armScript, buildScript } from './removal-force-guest-arm-scripts.ts';
/// ```
use crate::check_guest_removal_force_arm_scripts::{
    ARM_LOG,
    SKIP_WORD,
    arm_script,
    build_script,
};

/// Import the arm catalog helpers.
/// What:
///     `filterset_of` joins selected test predicates and `markers_of` lists
///     the promised marker lines (siblings `selected_arms` validates the word).
/// Why:
///     The arm step passes both to `arm_script` and checks the markers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { filtersetOf, markersOf } from './removal-force-guest-arms.ts';
/// ```
use crate::check_guest_removal_force_arms::{
    filterset_of,
    markers_of,
};

/// Import this driver's constants and options.
/// What:
///     `ARM_SHELL_LOG`,
/// `BUILD_LOG`,
/// the finish margins,
/// timeout bounds and `RUN_LABEL` are the captured driver values;
/// `RemovalForceOptions` is the resolved option record.
/// Why:
///     Every step reads its fixed log names and timeouts from those constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ARM_FINISH_MARGIN_MS, ARM_SHELL_LOG, ARM_TIMEOUT_MS, BUILD_FINISH_MARGIN_MS, BUILD_LOG, CRATE_BUILD_TIMEOUT_MS, RUN_LABEL } from './removal-force-guest.ts';
/// ```
use crate::check_guest_removal_force_options::{
    ARM_FINISH_MARGIN_MS,
    ARM_SHELL_LOG,
    ARM_TIMEOUT_MS,
    BUILD_FINISH_MARGIN_MS,
    BUILD_LOG,
    CRATE_BUILD_TIMEOUT_MS,
    RUN_LABEL,
    RemovalForceOptions,
};

/// Import the shared arm-log checks.
/// What:
///     `missing_markers` lists promised lines absent from a pulled log and
///     `holds_line_starting_with` finds the skip prefix at a line start.
/// Why:
///     The arm step refuses missing markers before checking the skip prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdsLineStartingWith, missingMarkers } from '../bin/mvm-guest-arm-log.ts';
/// ```
use git_policy_cli_container_tests::guest_script_arm_log::{
    holds_line_starting_with,
    missing_markers,
};

/// Import the backend record and the backend word record.
/// What:
///     `GuestBackend` is the full backend used by recipe and snapshot helpers,
///     and `GuestScriptBackendWords` is the smaller record used by script
///     helpers (siblings `GuestHostnameRule` is its hostname field).
/// Why:
///     The context carries both forms for the shared operations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackend } from '../bin/mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
/// Import the provider-aware backend words record.
/// What:
///     `GuestScriptBackendWords` holds the guest name words,
///     hostname rule and shared folder that guest script helpers read.
/// Why:
///     `RemovalForceRun` carries one alongside the full backend and passes it to the detached start,
///     completion and pull helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestScriptBackendWords } from '../bin/mvm-guest-backend-words.ts';
/// ```
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;

/// Import the chosen guest and guest facts records.
/// What:
///     `GuestChosen` is the script helper record and `GuestFacts` the recipe
///     and snapshot record,
/// both holding a name and log folder.
/// Why:
///     The steps convert the resolved options into each helper's input type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestFacts = { readonly name: string; readonly logDir: string };
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
/// Import the chosen guest name and log folder record.
/// What:
///     `GuestChosen` holds the guest's name and its log folder,
///     the pair the shared script helpers take.
/// Why:
///     Every step method of `RemovalForceRun` takes one to name its guest and find its logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestChosen = { readonly name: string; readonly logDir: string };
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;

/// Import the shared detached completion helper.
/// What:
///     `complete_detached_with_runner` waits for a detached script's `DONE=`
///     line and pulls its log through the injected runner.
/// Why:
///     Build and arm steps share that exact completion and refusal behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { completeDetachedWithRunner } from '../bin/mvm-guest-detached-script.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_completion::complete_detached_with_runner;

/// Import the shared shared-folder preparation hook.
/// What:
///     `ensure_guest_shared_folder` runs a backend's one-time folder-making command through the injected runner.
/// Why:
///     Detached starts prepare the shared folder once per guest on SSH-backed backends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ensureTheGuestSharedFolder } from '../bin/mvm-guest-shared-folder.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::ensure_guest_shared_folder;

/// Import the shared host command helpers.
/// What:
///     `push_worktree_snapshot` packages the wrapper tree and pushes it,
/// and `recipe` runs one visible recipe step (sibling `host` logs a command).
/// Why:
///     The driver delegates snapshot and recipe steps to those shared bodies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pushWorktreeSnapshot, recipe } from '../bin/mvm-guest-host-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::{
    push_worktree_snapshot,
    recipe,
};

/// Import the injectable program runner trait.
/// What:
///     `ProgramRunner` runs step,
///     quiet,
///     visible and host-query commands (siblings `SupervisorProgramRunner`
///     and test fakes implement it).
/// Why:
///     Every shared helper takes this trait so tests start no real programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // spawn(program, args) with scripted answers in tests
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;

/// Import the shared step command functions.
/// What:
///     `run_quiet_step_command`,
///     `run_required_step_command` and `run_step_command` wrap the runner with the captured log and failure behavior.
/// Why:
///     The detached-start and pull helpers accept those command closures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runQuietStepCommand, runRequiredStepCommand, runStepCommand } from '../bin/mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_step_commands::{
    run_quiet_step_command,
    run_required_step_command,
    run_step_command,
};

/// Import the shared whole-run lifecycle types.
/// What:
///     `GuestRunStepSet` supplies create,
///     prepare,
///     work and destroy steps;
///     `GuestRunReporter` receives kept and refusal lines;
///     `run_whole_guest_run` runs them in order.
/// Why:
///     The driver's `all` step is exactly that shared lifecycle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runWholeGuestRun } from '../bin/mvm-guest-whole-run.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_whole_run::{
    GuestRunReporter,
    GuestRunStepSet,
    run_whole_guest_run,
};

/// Import the shared refusal record.
/// What:
///     `GuestScriptRefusal` carries the TypeScript error class name and sentence.
/// Why:
///     Every step returns that typed refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError(message);
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// Import the detached-start operation and its command request models.
/// What:
///     `start_detached_guest_script` writes and pushes the two script files
///     and starts the launcher;
///     the request records type its required and quiet commands.
/// Why:
///     Build and arm share that one detached start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startDetachedGuestScript } from '../bin/mvm-guest-detached-script.ts';
/// ```
use git_policy_cli_container_tests::guest_script_detached_start::start_detached_guest_script;
/// Import the two request records the detached starter's callbacks take.
/// What:
///     `GuestStepCommandRequest` holds a logged step's log folder,
///     program,
///     argument words,
///     log and bound;
///     `GuestQuietCommandRequest` is the same without a log.
/// Why:
///     `start_detached` writes one closure over each record type to hand to the shared starter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface GuestStepCommandRequest { logDirectory: string; program: string; argumentWords: string[]; log: string; timeoutMilliseconds: number }
/// ```
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};

/// Import the shared pulled-log helper.
/// What:
///     `pull_guest_log` copies one guest log and probes whether an absent pull
///     means a missing guest file or a failed copy.
/// Why:
///     The arm step pulls `removal-force-arm.log` through that helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pullGuestLog } from '../bin/mvm-guest-detached-script.ts';
/// ```
use git_policy_cli_container_tests::guest_script_detached_log_files::pull_guest_log;

/// Import the one-time prepared-guest marks.
/// What:
///     `PreparedGuests` remembers guest names whose shared folder was already
///     prepared in this process (sibling `prepared` set in TypeScript).
/// Why:
///     Build and arm share one prepared record so a backend's install command runs once per guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prepared = new Set<string>();
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;

/// Import the name-check choice for detached scripts.
/// What:
///     `GuestNameCheck::None` puts no hostname check in either script file,
///     matching this driver's `nameCheck: 'none'`.
/// Why:
///     Both removal-force detached scripts carry no hostname check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// nameCheck: 'none'
/// ```
use git_policy_cli_container_tests::guest_script_script_text::GuestNameCheck;

/// What:
///  One removal-force run's shared state:
///  its options,
///  backend,
///  backend words,
///  injectable program runner,
///  prepared guest marks and snapshot package root.
///  The runner is a mutable reference because the caller owns it and reads
///  its recorded calls after the run (siblings owned runner would hide them).
/// Why:
///  Every step shares those values while the CLI remains one thin dispatch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const backend = guestBackend();
/// const runOptions = options();
/// ```
pub struct RemovalForceRun<'runner, Runner: ProgramRunner> {
    /// What:
    ///  The resolved driver options.
    /// Why:
    ///  The steps read the guest name,
    ///  log folder and selected arms from it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const runOptions = options();
    /// ```
    pub options: RemovalForceOptions,
    /// What:
    ///  The resolved backend record.
    /// Why:
    ///  Recipe and snapshot calls pass it to the shared helpers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const backend = guestBackend();
    /// ```
    pub backend: GuestBackend,
    /// What:
    ///  The backend words record with the virtual provider hostname rule.
    /// Why:
    ///  Detached scripts and arm names read the hostname from it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // backend.hostnameOf(name)
    /// ```
    pub backend_words: GuestScriptBackendWords,
    /// What:
    ///  The program runner every shared operation calls.
    /// Why:
    ///  Production supplies the supervisor runner and tests a scripted fake.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spawn(program, argumentWords, { env });
    /// ```
    pub runner: &'runner mut Runner,
    /// What:
    ///  The guests whose shared folder was already prepared.
    /// Why:
    ///  Build and arm share this process-level mark.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const prepared = new Set<string>();
    /// ```
    pub prepared: PreparedGuests,
    /// What:
    ///  The repository `package` folder the snapshot copy reads.
    /// Why:
    ///  The build step copies the wrapper and its path crates from there.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const packageRoot = resolve(import.meta.dirname, '../../..');
    /// ```
    pub package_root: PathBuf,
}

/// What:
///     `impl<'runner, Runner: ProgramRunner> RemovalForceRun<'runner, Runner>` gives one removal-force run its
///     operations:
///     `new` builds it,
///     `recipe` runs a visible recipe step,
///     `build` pushes the snapshot and builds the crate detached,
///     `arm` runs the selected arms and judges their markers,
///     `all` runs the shared lifecycle,
///     and `start_detached`,
///     `complete_detached` and `pull_arm_log` are their shared command steps.
/// Why:
///     Every step reads the one run's options,
///     backend,
///     backend words,
///     runner,
///     prepared marks and package root,
///     so the CLI stays one thin dispatch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RemovalForceRun { recipe() {} build() {} arm() {} all() {} }
/// ```
impl<'runner, Runner: ProgramRunner> RemovalForceRun<'runner, Runner> {
    /// Build one run context from resolved values and an injected runner.
    pub fn new(
        options: RemovalForceOptions,
        backend: GuestBackend,
        backend_words: GuestScriptBackendWords,
        runner: &'runner mut Runner,
        package_root: PathBuf,
    ) -> Self {
        return Self {
            options,
            backend,
            backend_words,
            runner,
            prepared: PreparedGuests::new(),
            package_root,
        };
    }

    /// What:
    ///  Run one visible recipe step (create,
    ///  prepare or destroy) for the chosen guest.
    /// Why:
    ///  The driver's three recipe steps and the whole-run steps share it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await runGuestRecipeStep({ name, logDirectory, step, extraArgumentWords: [] });
    /// ```
    pub fn recipe(
        &mut self,
        chosen: &GuestChosen,
        step: &str,
    ) -> Result<(), GuestScriptRefusal> {
        // What: Build the recipe's guest facts from the chosen guest.
        // Why: The shared recipe helper takes that record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const facts = { name: chosen.name, logDir: chosen.logDir };
        // ```
        let facts: GuestFacts = GuestFacts {
            name: chosen.name.clone(),
            log_dir: chosen.log_dir.clone(),
        };
        // What: Run the recipe through the shared helper and backend.
        // Why: Its argument order and nonzero refusal match TypeScript.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await recipe({ chosen: facts, step, backend });
        // ```
        return recipe(&mut *self.runner, &facts, step, &[], &self.backend);
    }

    /// What:
    ///  Push the checkout snapshot,
    ///  start the crate build script detached and wait for its log ending.
    /// Why:
    ///  This is the driver's `build` step with the captured logs and bounds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await pushWorktreeSnapshot({ chosen });
    /// await startDetachedGuestScript({ chosen, script: buildScript({ fresh }), log: 'removal-force-build.log', timeoutMilliseconds: CRATE_BUILD_TIMEOUT_MS, nameCheck: 'none' });
    /// await awaitDetachedGuestScript({ chosen, log: 'removal-force-build.log', finishTimeoutMilliseconds: CRATE_BUILD_TIMEOUT_MS + BUILD_FINISH_MARGIN_MS });
    /// ```
    pub fn build(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // What: Build the guest facts for the snapshot helper.
        // Why: The snapshot copy reads the guest name and log folder from it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const facts = { name: chosen.name, logDir: chosen.logDir };
        // ```
        let facts: GuestFacts = GuestFacts {
            name: chosen.name.clone(),
            log_dir: chosen.log_dir.clone(),
        };
        // What: Package and push the wrapper snapshot into the guest.
        // Why: The guest build unpacks the pushed subject archive.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await pushWorktreeSnapshot({ chosen: facts });
        // ```
        push_worktree_snapshot(
            &mut *self.runner,
            &self.backend,
            &facts,
            self.package_root.as_path(),
        )?;
        // What: Build the build script for this run's fresh decision.
        // Why: `--fresh` controls whether the old guest tree is removed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const script = buildScript({ fresh: runOptions.fresh });
        // ```
        let script: String = build_script(self.options.fresh);
        // What: Write and start the detached build script in the guest.
        // Why: The guest build outlives its starting command.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await startDetachedGuestScript({ chosen, script, log: BUILD_LOG, timeoutMilliseconds: CRATE_BUILD_TIMEOUT_MS, nameCheck: 'none' });
        // ```
        self.start_detached(chosen, script.as_str(), BUILD_LOG, CRATE_BUILD_TIMEOUT_MS)?;
        // What: Wait for the build log's ending status and pull its log.
        // Why: A failed or empty build log refuses the step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await awaitDetachedGuestScript({ chosen, log: BUILD_LOG, finishTimeoutMilliseconds: CRATE_BUILD_TIMEOUT_MS + BUILD_FINISH_MARGIN_MS });
        // ```
        let _pulled: String = self.complete_detached(
            chosen,
            BUILD_LOG,
            CRATE_BUILD_TIMEOUT_MS + BUILD_FINISH_MARGIN_MS,
        )?;
        return Ok(());
    }

    /// What:
    ///  Start the arm-shell script,
    ///  judge its ending and pull the arm log,
    ///  then require every selected marker and no skipped line.
    /// Why:
    ///  This is the driver's `arm` step with its exact check order and refusal sentences.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await startDetachedGuestScript({ chosen, script: armScript(...), log: ARM_SHELL_LOG, ... });
    /// const failed = await theArmsEnding({ chosen });
    /// const pulled = await pullGuestLog({ chosen, file: ARM_LOG, log: 'host-pull-arm.log' });
    /// ```
    pub fn arm(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // What: Build the selected arms' nextest filterset.
        // Why: The arm script runs exactly those tests.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const filterset = filtersetOf({ arms: runOptions.arms });
        // ```
        let filterset: String = filterset_of(self.options.arms.as_slice());
        // What: Collect every promised marker line.
        // Why: The script greps them and the driver requires them in the pull.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const markers = markersOf({ arms: runOptions.arms });
        // ```
        let markers: Vec<String> = markers_of(self.options.arms.as_slice());
        // What: Name the guest through the backend hostname rule.
        // Why: The arm script exports this word for the guest's own arms.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // backend.hostnameOf(chosen.name)
        // ```
        let guest_hostname: String = self.backend_words.hostname_of(chosen.name.as_str());
        // What: Build the arm shell script text.
        // Why: It carries the guest name,
        // filterset and marker checks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const script = armScript({ name: backend.hostnameOf(chosen.name), filterset, markers });
        // ```
        let script: String = arm_script(
            guest_hostname.as_str(),
            filterset.as_str(),
            markers.as_slice(),
        );
        // What: Start the detached arm shell.
        // Why: The arm nextest run outlives its launcher command.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await startDetachedGuestScript({ chosen, script, log: ARM_SHELL_LOG, timeoutMilliseconds: ARM_TIMEOUT_MS, nameCheck: 'none' });
        // ```
        self.start_detached(chosen, script.as_str(), ARM_SHELL_LOG, ARM_TIMEOUT_MS)?;
        // What: Wait for the shell ending and keep its refusal text when it fails.
        // Why: Missing markers report that ending beside their own refusal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const failed = await theArmsEnding({ chosen }); // caughtValueText on failure
        // ```
        let failed: String = match self.complete_detached(
            chosen,
            ARM_SHELL_LOG,
            ARM_TIMEOUT_MS + ARM_FINISH_MARGIN_MS,
        ) {
            Ok(_pulled) => String::new(),
            Err(refusal) => refusal.message().to_owned(),
        };
        // What: Pull the arm log written by the guest's nextest run.
        // Why: Every marker and skipped-line check reads this pulled text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pulled = await pullGuestLog({ chosen, file: ARM_LOG, log: 'host-pull-arm.log' });
        // ```
        let pulled: String = self.pull_arm_log(chosen)?;
        // What: List markers the pulled arm log lacks.
        // Why: A missing marker means the arm returned without doing its scene.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const missing = missingMarkers({ text: pulled, markers });
        // ```
        let missing: Vec<String> = missing_markers(pulled.as_str(), markers.as_slice());
        if !missing.is_empty() {
            // What: Refuse with every missing marker and the shell ending.
            // Why: This check runs before the `SKIPPED` check.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new GuestDriverError(`the pulled arm log lacks ${missing.join('; ')}, so the guest ran the arm without performing it: ${failed}`);
            // ```
            let message: String = format!(
                "the pulled arm log lacks {}, so the guest ran the arm without performing it: {failed}",
                missing.join("; ")
            );
            return Err(GuestScriptRefusal::guest_driver(message));
        }
        // What: Refuse a pulled log with a line beginning with the skip word.
        // Why: A returning arm is not a passing arm.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (holdsLineStartingWith({ text: pulled, word: SKIP_WORD })) throw new GuestDriverError('the pulled arm log holds a SKIPPED line, so the arm did not run');
        // ```
        if holds_line_starting_with(pulled.as_str(), SKIP_WORD) {
            return Err(GuestScriptRefusal::guest_driver(String::from(
                "the pulled arm log holds a SKIPPED line, so the arm did not run",
            )));
        }
        if !failed.is_empty() {
            // What: Refuse a nonzero arm shell ending when markers passed.
            // Why: The arm script itself reported failure.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (failed !== '') throw new GuestDriverError(`the arm script ended nonzero: ${failed}`);
            // ```
            return Err(GuestScriptRefusal::guest_driver(format!(
                "the arm script ended nonzero: {failed}"
            )));
        }
        return Ok(());
    }

    /// What:
    ///  Run create,
    ///  prepare,
    ///  build-then-arm and destroy in order,
    ///  destroying the guest even when preparation or work refused.
    /// Why:
    ///  This is the driver's `all` step over the shared lifecycle.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await runWholeGuestRun({ label: 'git-policy removal-force guest', chosen, keepGuest, steps: { ...recipeSteps, work: buildThenArm } });
    /// ```
    pub fn all<Reporter: GuestRunReporter>(
        &mut self,
        chosen: &GuestChosen,
        reporter: &mut Reporter,
    ) -> Result<(), GuestScriptRefusal> {
        // What: Read the keep decision before lending the run to the steps.
        // Why: The shared lifecycle takes the boolean by value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const keepGuest = runOptions.keepGuest;
        // ```
        let keep_guest: bool = self.options.keep_guest;
        // What: Wrap this run in the shared step trait.
        // Why: `run_whole_guest_run` dispatches create,
        // prepare,
        // work and destroy through it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const steps = { create, prepare, work, destroy };
        // ```
        let mut steps: RemovalForceAllSteps<'_, 'runner, Runner> = RemovalForceAllSteps {
            run: self,
        };
        return run_whole_guest_run(RUN_LABEL, chosen, keep_guest, &mut steps, reporter);
    }

    /// What:
    ///  Write and push a detached script's two files and run its launcher.
    ///  `script` and `log` are borrowed for the call and the result is the shared typed refusal.
    /// Why:
    ///  Build and arm share the same detached start with `nameCheck: 'none'`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await startDetachedGuestScript({ chosen, script, log, timeoutMilliseconds, nameCheck: 'none', backend });
    /// ```
    fn start_detached(
        &mut self,
        chosen: &GuestChosen,
        script: &str,
        log: &str,
        timeout_milliseconds: i64,
    ) -> Result<(), GuestScriptRefusal> {
        // What: Share the one runner through every callback.
        // Why: The shared helper calls ensure,
        // required and quiet operations one after another.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // every callback uses the one runner
        // ```
        let runner_cell: RefCell<&mut Runner> = RefCell::new(&mut *self.runner);
        let prepared_cell: RefCell<&mut PreparedGuests> = RefCell::new(&mut self.prepared);
        // What: Ensure the backend's shared folder before a push.
        // Why: SSH-backed guests need `/mnt/shared` made once per guest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ensureTheGuestSharedFolder({ chosen, backend })
        // ```
        let mut ensure = |guest: &GuestChosen,
                          _words: &GuestScriptBackendWords|
         -> Result<(), GuestScriptRefusal> {
            let mut runner_borrow = runner_cell.borrow_mut();
            let mut prepared_borrow = prepared_cell.borrow_mut();
            let runner_ref: &mut Runner = &mut **runner_borrow;
            let prepared_ref: &mut PreparedGuests = &mut **prepared_borrow;
            return ensure_guest_shared_folder(runner_ref, prepared_ref, &self.backend, guest);
        };
        // What: Run one required push command through the shared runner.
        // Why: Push failures keep their failed output and refusal sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // runRequiredStepCommand(request)
        // ```
        let mut run_required =
            |request: &GuestStepCommandRequest| -> Result<(), GuestScriptRefusal> {
                let mut runner_borrow = runner_cell.borrow_mut();
                let runner_ref: &mut Runner = &mut **runner_borrow;
                return run_required_step_command(runner_ref, request);
            };
        // What: Run one quiet launcher command through the shared runner.
        // Why: The launcher's status alone is the host's immediate news.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // runQuietStepCommand(request)
        // ```
        let mut run_quiet =
            |request: &GuestQuietCommandRequest| -> Result<i32, GuestScriptRefusal> {
                let mut runner_borrow = runner_cell.borrow_mut();
                let runner_ref: &mut Runner = &mut **runner_borrow;
                return run_quiet_step_command(runner_ref, request);
            };
        // What: Start the script detached and return its outcome.
        // Why: The shared body owns file names,
        // pushes and launcher refusal text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return await startDetachedGuestScript({ chosen, script, log, timeoutMilliseconds, nameCheck: 'none', backend });
        // ```
        return start_detached_guest_script(
            chosen,
            script,
            log,
            timeout_milliseconds,
            GuestNameCheck::None,
            &self.backend_words,
            &mut ensure,
            &mut run_required,
            &mut run_quiet,
        );
    }

    /// What:
    ///  Wait for one detached log's ending status and pull its content.
    ///  `log` is borrowed and the result owns the pulled text or refusal.
    /// Why:
    ///  Build and arm both wait for the guest's `DONE=` status line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return await awaitDetachedGuestScript({ chosen, log, finishTimeoutMilliseconds });
    /// ```
    fn complete_detached(
        &mut self,
        chosen: &GuestChosen,
        log: &str,
        finish_timeout_milliseconds: i64,
    ) -> Result<String, GuestScriptRefusal> {
        return complete_detached_with_runner(
            &mut *self.runner,
            &self.backend_words,
            chosen,
            log,
            finish_timeout_milliseconds,
        );
    }

    /// What:
    ///  Pull the arm log through `mvm` and the guest file-hold probe.
    ///  The result owns the pulled text or the shared refusal.
    /// Why:
    ///  Arm marker checks read that exact copied log.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return await pullGuestLog({ chosen, file: ARM_LOG, log: 'host-pull-arm.log', backend });
    /// ```
    fn pull_arm_log(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<String, GuestScriptRefusal> {
        let runner_cell: RefCell<&mut Runner> = RefCell::new(&mut *self.runner);
        let mut run_step = |request: &GuestStepCommandRequest| -> Result<i32, GuestScriptRefusal> {
            let mut runner_borrow = runner_cell.borrow_mut();
            let runner_ref: &mut Runner = &mut **runner_borrow;
            return run_step_command(runner_ref, request);
        };
        let mut run_quiet =
            |request: &GuestQuietCommandRequest| -> Result<i32, GuestScriptRefusal> {
                let mut runner_borrow = runner_cell.borrow_mut();
                let runner_ref: &mut Runner = &mut **runner_borrow;
                return run_quiet_step_command(runner_ref, request);
            };
        return pull_guest_log(
            chosen,
            ARM_LOG,
            "host-pull-arm.log",
            &self.backend_words,
            &mut run_step,
            &mut run_quiet,
        );
    }
}

/// What:
///  The shared lifecycle's four steps over one `RemovalForceRun`.
/// Why:
///  `run_whole_guest_run` needs a typed step set;
///  the work step runs the build and then the arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const steps = { create, prepare, work: async (chosen) => { await build({ chosen }); await arm({ chosen }); }, destroy };
/// ```
struct RemovalForceAllSteps<'run, 'runner, Runner: ProgramRunner> {
    /// The borrowed run whose methods implement the steps.
    run: &'run mut RemovalForceRun<'runner, Runner>,
}

/// What:
///     `impl<'run, 'runner, Runner: ProgramRunner> GuestRunStepSet for RemovalForceAllSteps<'run, 'runner, Runner>`
///     supplies the four steps the whole-run lifecycle calls:
///     create,
///     prepare and destroy through the run's recipe,
///     and `work` running the build and then the arm.
/// Why:
///     `run_whole_guest_run` dispatches those four in order and destroys the guest after a failed preparation or work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const steps = { create, prepare, work: buildThenArm, destroy };
/// ```
impl<'run, 'runner, Runner: ProgramRunner> GuestRunStepSet
    for RemovalForceAllSteps<'run, 'runner, Runner>
{
    /// What:
    ///  Run the recipe's create step.
    /// Why:
    ///  Only a successful create gives this run a guest to destroy.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await recipeSteps.create({ chosen });
    /// ```
    fn create(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        return self.run.recipe(chosen, "create");
    }

    /// What:
    ///  Run the recipe's prepare step.
    /// Why:
    ///  The guest installs OpenZFS and the toolchain before building.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await recipeSteps.prepare({ chosen });
    /// ```
    fn prepare(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        return self.run.recipe(chosen, "prepare");
    }

    /// What:
    ///  Build the crate and then run the selected arms.
    /// Why:
    ///  This is the driver's own work inside the whole run.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await build({ chosen });
    /// await arm({ chosen });
    /// ```
    fn work(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        self.run.build(chosen)?;
        return self.run.arm(chosen);
    }

    /// What:
    ///  Run the recipe's destroy step.
    /// Why:
    ///  The whole run removes its throwaway guest here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await recipeSteps.destroy({ chosen });
    /// ```
    fn destroy(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        return self.run.recipe(chosen, "destroy");
    }
}
