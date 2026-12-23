//! What:
//!  The removal-lineage guest CLI's validated options,
//!  backend resolution,
//!  step dispatch,
//!  whole-run step set and log-folder creation.
//! Why:
//!  The binary stays thin while this reusable module keeps the captured option order,
//!  backend-before-step validation,
//!  log folder path and multiple-failure lifecycle testable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const chosen = guestDriverOptions({ argv, defaultName, defaultLogDir });
//! guestBackend();
//! const step = steps.get(chosen.step);
//! await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
//! await step(chosen);
//! ```

// What: The shared clap command and its typed option conversions.
// Why: The CLI keeps the shared guest flags and defaults without rescanning argv.
//
// In TS you'd write (pseudocode):
// ```ts
// import { guestDriverOptions } from '../bin/mvm-guest-options.ts';
// ```
/// Import the shared clap command parser.
/// What:
///     `parse_guest_driver_command(arguments)` parses the shared guest flags with clap and answers the typed command or
///     clap's own usage error.
/// Why:
///     The CLI parses its command line through it and keeps the shared flags and defaults.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseGuestDriverCommand } from '../bin/mvm-guest-options.ts';
/// ```
use git_policy_cli_container_tests::guest_options_clap::parse_guest_driver_command;
/// Import the three shared conversions of a parsed command.
/// What:
///     `guest_cli_options_from_command(command, defaultName, defaultLogDir)` builds the shared options record;
///     `guest_cli_backend_from_command(command, envWord)` resolves the backend from the parsed flags and the environment
///     word;
///     `guest_cli_chosen_of(options)` builds the chosen guest record.
/// Why:
///     The CLI turns one parsed command into its options,
///     backend and chosen guest through these shared helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestCliBackendFromCommand, guestCliChosenOf, guestCliOptionsFromCommand } from '../bin/guest-execution-hooks.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::{
    guest_cli_backend_from_command,
    guest_cli_chosen_of,
    guest_cli_options_from_command,
};

// What: The shared backend, chosen guest and options records.
// Why: Selection and dispatch pass the same records every guest helper reads.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { GuestBackend } from '../bin/mvm-guest-backend.ts';
// ```
/// Import the resolved guest backend record.
/// What:
///     `GuestBackend` names the backend,
///     its `mvm` argument words and its hostname rule.
/// Why:
///     The selected step record and the whole-run step set carry the resolved backend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackend } from '../bin/mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
/// Import the guest facts record the recipe and snapshot helpers take.
/// What:
///     `GuestFacts` holds the guest's name and log folder.
/// Why:
///     The whole-run step set's create,
///     prepare and destroy methods build one from the guest the lifecycle passes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts } from '../bin/mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
/// Import the shared parsed driver options record.
/// What:
///     `GuestDriverOptions` holds the parsed step,
///     guest name,
///     log folder and `--keep-guest` flag.
/// Why:
///     The selected step record holds one and the whole-run steps read the keep flag from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestDriverOptions } from '../bin/mvm-guest-options.ts';
/// ```
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
/// Import the chosen guest name and log folder record.
/// What:
///     `GuestChosen` holds the guest's name and its log folder.
/// Why:
///     Step dispatch builds one from the options and the lifecycle passes it to each step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from '../bin/mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;

// What: The shared whole-run lifecycle and its reporter trait.
// Why: The `all` step creates, prepares, works and destroys in the captured order.
//
// In TS you'd write (pseudocode):
// ```ts
// import { runWholeGuestRun } from '../bin/mvm-guest-whole-run.ts';
// ```
/// Import the injectable program boundary every command runs through.
/// What:
///     `ProgramRunner` is the trait a runner implements to run steps and host queries.
/// Why:
///     The whole-run step set is generic in `Runner: ProgramRunner` so tests pass a recording stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '../bin/mvm-guest-step-command.ts';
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
///     The CLI's `all` step delegates to that lifecycle with its own step set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runWholeGuestRun, type GuestRunReporter, type GuestRunStepSet } from '../bin/mvm-guest-whole-run.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_whole_run::{
    GuestRunReporter,
    GuestRunStepSet,
    run_whole_guest_run,
};

// What: The shared refusal and prepared-folder state.
// Why: A refusal keeps its TypeScript class name and prepared guests stay once per process.
//
// In TS you'd write (pseudocode):
// ```ts
// import { GuestDriverError } from '../bin/mvm-guest-error.ts';
// ```
/// Import the typed refusal the CLI and driver carry.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     The CLI error enum wraps one and the driver's step functions answer it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError("unknown step 'no-such-step'; use create, prepare, run, destroy, all");
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the record of which guests already had their shared folder prepared.
/// What:
///     `PreparedGuests` remembers each guest name whose shared folder was already made.
/// Why:
///     The whole-run step set holds a borrowed one so its push and arm steps prepare the folder once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prepared = new Set<string>();
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;

// What: This driver group's step functions and values.
// Why: Dispatch calls the reusable driver functions with one resolved backend.
//
// In TS you'd write (pseudocode):
// ```ts
// // removal-lineage-proof-guest.ts body
// ```
/// Import this driver's step functions,
/// defaults and labels.
/// What:
///     `DEFAULT_GUEST_NAME` and `DRIVER_LABEL` are the driver's default guest name and line label;
///     `RemovalLineageStep` names the five steps;
///     `create`,
///     `prepare` and `destroy` run the recipe steps;
///     `default_log_directory` and `make_log_folder` build and create the log folder;
///     and `hostname_of_run_backend` names the guest through the backend's hostname rule.
/// Why:
///     The CLI resolves the options,
///     creates the log folder and dispatches each step through these driver values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { create, defaultLogDirectory, destroy, DRIVER_LABEL, hostnameOfRunBackend, makeLogFolder, prepare, type RemovalLineageStep, DEFAULT_GUEST_NAME } from './removal-lineage-proof-guest.ts';
/// ```
use crate::check_guest_removal_lineage_driver::{
    DEFAULT_GUEST_NAME,
    DRIVER_LABEL,
    RemovalLineageStep,
    create,
    default_log_directory,
    destroy,
    hostname_of_run_backend,
    make_log_folder,
    prepare,
};
/// Import the driver's run step.
/// What:
///     `run_guest_removal_lineage_work` pushes the snapshot,
///     builds the crate detached,
///     runs the arm script detached and judges the pulled log.
/// Why:
///     The CLI's `run` step and the whole-run step set's `work` method call it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGuestRemovalLineageWork } from './removal-lineage-proof-guest-run.ts';
/// ```
use crate::check_guest_removal_lineage_run::run_guest_removal_lineage_work;

/// Import the borrowed and owned path types.
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` is an owned one,
///     whose siblings are `String` and `Path::join`.
/// Why:
///     The CLI borrows the package root and stores an owned copy in the whole-run step set for the snapshot copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// One failure of the reusable CLI run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // clap usage error or thrown Error / GuestDriverError
/// ```
pub enum GuestRemovalLineageCliError {
    /// The shared clap parser refused the command line.
    Usage(
        /// The clap usage error whose exit status and printed message the binary reports.
        clap::Error,
    ),
    /// The driver refused with a named error and sentence.
    Refusal(
        /// The typed refusal the driver returned,
        /// carrying its class name and sentence.
        GuestScriptRefusal,
    ),
}

/// The resolved options,
/// backend and step one command line selects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Selected = { options: GuestDriverOptions; backend: GuestBackend; step: Step };
/// ```
pub struct SelectedRemovalLineageStep {
    /// The parsed step,
    /// name,
    /// log folder and keep flag.
    pub options: GuestDriverOptions,
    /// The resolved backend record.
    pub backend: GuestBackend,
    /// The validated driver step.
    pub step: RemovalLineageStep,
}

/// Parse the command line and resolve its backend before validating its step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = guestDriverOptions({ argv, defaultName, defaultLogDir });
/// const backend = guestBackend();
/// const step = steps.get(chosen.step);
/// if (step === undefined) throw new GuestDriverError(...);
/// ```
pub fn select_removal_lineage_step(
    argv: &[String],
    backend_env: Option<&str>,
) -> Result<SelectedRemovalLineageStep, GuestRemovalLineageCliError> {
    // Parse the shared flags with clap and convert to shared options.
    // Why: The Rust entry keeps clap diagnostics and one options record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chosen = guestDriverOptions({ argv, defaultName, defaultLogDir });
    // ```
    let command = parse_guest_driver_command(argv)
        .map_err(GuestRemovalLineageCliError::Usage)?;
    let default_log_dir: String = default_log_directory()
        .to_string_lossy()
        .into_owned();
    let options: GuestDriverOptions = guest_cli_options_from_command(
        &command,
        DEFAULT_GUEST_NAME,
        default_log_dir.as_str(),
    );
    // Resolve the backend before the step lookup, as the TypeScript driver does.
    // Why: A run naming no backend refuses even when its step is also unknown.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const backend = guestBackend();
    // ```
    let backend: GuestBackend = match guest_cli_backend_from_command(&command, backend_env)
    {
        Ok(resolved) => resolved,
        Err(error) => {
            return Err(GuestRemovalLineageCliError::Refusal(
                GuestScriptRefusal::plain(error.message().to_owned()),
            ));
        }
    };
    // Validate the step word after the backend and before making the log folder.
    // Why: The exact unknown-step refusal is a GuestDriverError and writes nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const step = steps.get(chosen.step);
    // if (step === undefined) throw new GuestDriverError(`unknown step '${chosen.step}'; use ...`);
    // ```
    let Some(step) = RemovalLineageStep::parse(options.step.as_str()) else {
        return Err(GuestRemovalLineageCliError::Refusal(
            RemovalLineageStep::unknown_step_refusal(options.step.as_str()),
        ));
    };
    return Ok(SelectedRemovalLineageStep {
        options,
        backend,
        step,
    });
}

// What: The four-step set for one whole removal-lineage run.
// Why: Each step reuses the driver functions over one borrowed runner.
//
// In TS you'd write (pseudocode):
// ```ts
// const steps = { create, prepare, work: run, destroy };
// ```
/// What:
///     `struct RemovalLineageWholeRunSteps` holds what the four whole-run steps need for one removal-lineage run:
///     the borrowed runner,
///     the shared-folder preparation state,
///     the resolved backend,
///     the guest hostname baked into the arm script,
///     and the package root the snapshot copies.
/// Why:
///     The shared lifecycle calls create,
///     prepare,
///     `work` and destroy over this one record,
///     so the steps share the runner and backend the CLI resolved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const steps = { create, prepare, work: run, destroy };
/// ```
struct RemovalLineageWholeRunSteps<'borrow, Runner: ProgramRunner> {
    /// The runner every step command uses.
    runner: &'borrow mut Runner,
    /// The shared-folder preparation state kept across pushes.
    prepared: &'borrow mut PreparedGuests,
    /// The backend resolved for this run.
    backend: GuestBackend,
    /// The hostname baked into the arm script.
    hostname: String,
    /// The repository package root for the snapshot copy.
    package_root: PathBuf,
}

/// What:
///     `impl<Runner: ProgramRunner> GuestRunStepSet for RemovalLineageWholeRunSteps<'_, Runner>` supplies the four steps
///     the whole-run lifecycle calls:
///     create and prepare through the driver's recipe steps,
///     `work` through the driver's run step,
///     and destroy through the recipe so the guest goes even after a failed run step.
/// Why:
///     The CLI's `all` step runs that shared lifecycle over these four steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const steps = { create, prepare, work: run, destroy };
/// ```
impl<Runner: ProgramRunner> GuestRunStepSet for RemovalLineageWholeRunSteps<'_, Runner> {
    /// Create the guest.
    fn create(&mut self, chosen: &GuestChosen) -> Result<(), GuestScriptRefusal> {
        // Build guest facts and delegate to the driver's recipe create step.
        // Why: The recipe binding stays in one function.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await create({ chosen });
        // ```
        let facts: GuestFacts = GuestFacts {
            name: chosen.name.clone(),
            log_dir: chosen.log_dir.clone(),
        };
        return create(self.runner, &facts, &self.backend);
    }

    /// Prepare the guest.
    fn prepare(&mut self, chosen: &GuestChosen) -> Result<(), GuestScriptRefusal> {
        // Build guest facts and delegate to the driver's recipe prepare step.
        // Why: The recipe binding stays in one function.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await prepare({ chosen });
        // ```
        let facts: GuestFacts = GuestFacts {
            name: chosen.name.clone(),
            log_dir: chosen.log_dir.clone(),
        };
        return prepare(self.runner, &facts, &self.backend);
    }

    /// Push the snapshot and run the arms.
    fn work(&mut self, chosen: &GuestChosen) -> Result<(), GuestScriptRefusal> {
        // Run the driver's whole work step over the same runner and prepared state.
        // Why: The arm build and scripts stay one ordered operation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await run({ chosen });
        // ```
        return run_guest_removal_lineage_work(
            self.runner,
            self.prepared,
            &self.backend,
            chosen,
            self.hostname.as_str(),
            self.package_root.as_path(),
        );
    }

    /// Destroy the guest.
    fn destroy(&mut self, chosen: &GuestChosen) -> Result<(), GuestScriptRefusal> {
        // Build guest facts and delegate to the driver's recipe destroy step.
        // Why: The recipe binding stays in one function.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await destroy({ chosen });
        // ```
        let facts: GuestFacts = GuestFacts {
            name: chosen.name.clone(),
            log_dir: chosen.log_dir.clone(),
        };
        return destroy(self.runner, &facts, &self.backend);
    }
}

/// Execute one selected step after making its log folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
/// await step(chosen);
/// ```
pub fn run_selected_removal_lineage_step<Runner: ProgramRunner, Reporter: GuestRunReporter>(
    selected: SelectedRemovalLineageStep,
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    home: &Path,
    provider_records_override: Option<&str>,
    package_root: &Path,
    reporter: &mut Reporter,
) -> Result<(), GuestScriptRefusal> {
    // Convert options to the chosen guest record and make its log folder.
    // Why: Every selected step writes into that folder and checks the backend first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
    // ```
    let chosen: GuestChosen = guest_cli_chosen_of(&selected.options);
    make_log_folder(Path::new(chosen.log_dir.as_str()))?;
    // Compute the hostname the arm script exports for this backend.
    // Why: The script compares the guest's own hostname with this value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // script: armScript({ name: guestBackend().hostnameOf(chosen.name) });
    // ```
    let hostname: String = hostname_of_run_backend(
        &selected.backend,
        chosen.name.as_str(),
        home,
        provider_records_override,
    );
    // Dispatch on the validated step.
    // Why: Only the selected step's recipe or script commands run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await step(chosen);
    // ```
    return match selected.step {
        RemovalLineageStep::Create => {
            let facts: GuestFacts = GuestFacts {
                name: chosen.name.clone(),
                log_dir: chosen.log_dir.clone(),
            };
            create(runner, &facts, &selected.backend)
        }
        RemovalLineageStep::Prepare => {
            let facts: GuestFacts = GuestFacts {
                name: chosen.name.clone(),
                log_dir: chosen.log_dir.clone(),
            };
            prepare(runner, &facts, &selected.backend)
        }
        RemovalLineageStep::Run => run_guest_removal_lineage_work(
            runner,
            prepared,
            &selected.backend,
            &chosen,
            hostname.as_str(),
            package_root,
        ),
        RemovalLineageStep::Destroy => {
            let facts: GuestFacts = GuestFacts {
                name: chosen.name.clone(),
                log_dir: chosen.log_dir.clone(),
            };
            destroy(runner, &facts, &selected.backend)
        }
        RemovalLineageStep::All => {
            let mut steps: RemovalLineageWholeRunSteps<'_, Runner> =
                RemovalLineageWholeRunSteps {
                    runner,
                    prepared,
                    backend: selected.backend,
                    hostname,
                    package_root: package_root.to_path_buf(),
                };
            run_whole_guest_run(
                DRIVER_LABEL,
                &chosen,
                selected.options.keep_guest,
                &mut steps,
                reporter,
            )
        }
    };
}

/// Parse,
/// select and execute one removal-lineage CLI invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await removalLineageProofGuest(process.argv.slice(2));
/// ```
pub fn run_removal_lineage_cli<Runner: ProgramRunner, Reporter: GuestRunReporter>(
    argv: &[String],
    backend_env: Option<&str>,
    home: &Path,
    provider_records_override: Option<&str>,
    package_root: &Path,
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    reporter: &mut Reporter,
) -> Result<(), GuestRemovalLineageCliError> {
    // Select the step and execute it, mapping its refusal into the CLI error.
    // Why: The binary prints one named refusal and exits nonzero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chosen = guestDriverOptions(...); const step = steps.get(chosen.step); await step(chosen);
    // ```
    let selected: SelectedRemovalLineageStep = select_removal_lineage_step(argv, backend_env)?;
    return run_selected_removal_lineage_step(
        selected,
        runner,
        prepared,
        home,
        provider_records_override,
        package_root,
        reporter,
    )
    .map_err(GuestRemovalLineageCliError::Refusal);
}
