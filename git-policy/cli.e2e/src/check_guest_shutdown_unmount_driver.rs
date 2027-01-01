//! What:
//!  The reusable shutdown-unmount guest driver:
//!  its option and backend order,
//!  the five steps,
//!  the guest and host commands each step runs,
//!  and the refusal and output each outcome produces.
//! Why:
//!  This is the Rust port of `package/git-policy/cli/e2e/shutdown-unmount-guest.ts`.
//!  Every command uses the shared container-tests guest operations,
//!  bounds,
//!  argument builders,
//!  supervisor runner,
//!  log paths and refusal records,
//!  and the driver never performs a real shutdown or mount action.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const backend = guestBackend();
//! const chosen = guestDriverOptions({ argv, defaultName, defaultLogDir });
//! await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
//! await steps.get(chosen.step)(chosen);
//! ```

/// Import the shared guest bounds and file mode.
/// What:
///     `FOLDER_MODE` is the owner-only folder mode,
///     and the host command timeout and swap size are not repeated here.
/// Why:
///     The log folder is made with the same mode every captured case records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FOLDER_MODE } from '../bin/mvm-guest-bounds.ts';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::FOLDER_MODE;

/// Import the backend type and its environment variable name.
/// What:
///     `GuestBackend` owns the selected backend's `mvm` words,
///     root words and shared folder,
///     and `GUEST_BACKEND_ENV_VAR` names `MVM_BACKEND`.
/// Why:
///     Backend resolution happens before any option validation or folder creation,
///     exactly as the TypeScript module's top-level `guestBackend()` runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type GuestBackend, GUEST_BACKEND_ENV_VAR } from '../bin/mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::{
    GUEST_BACKEND_ENV_VAR,
    GuestBackend,
};

/// Import the guest CLI selection hook.
/// What:
///     `select_guest_cli` reads the shared driver options and resolves the
///     backend from the legacy command line scan and the environment word.
/// Why:
///     The captured TypeScript CLI accepts the first step word and first flag
///     occurrence exactly as the legacy scan does,
///     including the refusal sentences for a missing or unknown backend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const selection = selectGuestCli({ argv, defaultName, defaultLogDir, envWord });
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::select_guest_cli;

/// Import the shared guest recipe step.
/// What:
///     `recipe` runs one ZFS recipe step visibly and refuses a nonzero
///     status with the step and status in its sentence.
/// Why:
///     The driver's create,
///     prepare and destroy steps bind to this shared operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recipe({ chosen, step, backend });
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::recipe;

/// Import the shared guest program runner.
/// What:
///     `ProgramRunner` is the injectable boundary every command step runs through,
///     and `SupervisorProgramRunner` is its production implementation.
/// Why:
///     The driver's functions accept any runner,
///     so tests can replay recorded answers while production uses the accepted supervisor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SupervisorProgramRunner } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::{
    ProgramRunner,
    SupervisorProgramRunner,
};

/// Import the whole-run lifecycle and its traits.
/// What:
///     `run_whole_guest_run` runs create,
///     prepare,
///     work and destroy and destroys after a refusal,
///     `GuestRunStepSet` holds the four steps,
///     and `GuestRunReporter` reports the kept and refused-destruction lines.
/// Why:
///     The `all` step keeps the shared creation,
///     destruction and multiple-failure behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runWholeGuestRun({ label, chosen, keepGuest, steps });
/// ```
use git_policy_cli_container_tests::guest_execution_whole_run::{
    GuestRunReporter,
    GuestRunStepSet,
    run_whole_guest_run,
};

/// Import the guest facts and driver options records.
/// What:
///     `GuestFacts` carries the guest name and log folder,
///     and `GuestDriverOptions` adds the step word and keep flag.
/// Why:
///     Standalone steps take the smaller facts record while `all` reads the whole driver options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts } from '../bin/mvm-guest-guest-facts.ts';
/// import type { GuestDriverOptions } from '../bin/mvm-guest-options.ts';
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
/// Import the shared parsed driver options record.
/// What:
///     `GuestDriverOptions` holds the parsed step,
///     guest name,
///     log folder and `--keep-guest` flag.
/// Why:
///     The entry reads the step word,
///     guest name and log folder from it,
///     and the whole-run step set holds one for its run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestDriverOptions } from './mvm-guest-options.ts';
/// ```
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;

/// Import the shared path resolution helper.
/// What:
///     `resolve_path` makes a path absolute and resolves `.` and `..` lexically without touching the filesystem.
/// Why:
///     The TypeScript default log folder uses `path.resolve`,
///     so the Rust default uses the same lexical normalization.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// ```
use git_policy_cli_container_tests::release_smoke_paths::resolve_path;

/// Import the listing bridge built over the shared program runner.
/// What:
///     `ProgramRunnerRemoteMachine` presents the driver runner to the shared machine-listing module.
/// Why:
///     The create step asks the same three-answer listing question as the TypeScript driver.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await machineListing({ chosen, backend });
/// ```
use crate::check_guest_shutdown_unmount_listing_bridge::ProgramRunnerRemoteMachine;

/// Import the shared check-home environment binding for a driver's children.
/// What:
///     `supervisor_runner_from_inherited_environment` builds the production
///     `SupervisorProgramRunner` and applies a named `CHECK_HOME`.
/// Why:
///     The driver's production runner hands the check home to its children,
///     matching the captured TypeScript environment records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const given = await environmentAGuestDriversChildIsGiven();
/// ```
use crate::guest_check_home::supervisor_runner_from_inherited_environment;

/// Import the shared listing outcomes and refusal builder.
/// What:
///     `MachineListing` is the three-answer listing result and
///     `machine_listing` and `refusal_of_a_listing_that_could_not_be_read` own the listing command,
///     its last lines and its refusal sentence.
/// Why:
///     The create step must not create a guest when the listing could not be read or already names this guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listing = await machineListing({ chosen, backend });
/// ```
use git_policy_cli_container_tests::remote_machine_listing::{
    MachineListing,
    machine_listing,
    refusal_of_a_listing_that_could_not_be_read,
};

/// Import the chosen guest record.
/// What:
///     `GuestChosen` names the guest and its log folder.
/// Why:
///     The whole-run step set passes this smaller record to each lifecycle step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestChosen = { name: string; logDir: string };
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;

/// Import the shared guest refusal record.
/// What:
///     `GuestScriptRefusal` carries the refusal's TypeScript class name and exact sentence,
///     and distinguishes `GuestDriverError` from a plain `Error`.
/// Why:
///     Every driver step reports the captured refusal kind and message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError(message);
/// throw new Error(message);
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// Import the run step from its sibling module.
/// What:
///     `run` pushes the snapshot,
///     makes the pool,
///     builds the crate,
///     runs the arm and judges the pulled arm log.
/// Why:
///     The whole-run work step and the standalone run step call one shared run body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { run } from './shutdown-unmount-run.ts';
/// ```
use crate::check_guest_shutdown_unmount_run::run;

/// Import filesystem directory building and its mode option.
/// What:
///     `DirBuilder` makes the log folder recursively,
///     and `DirBuilderExt::mode` gives every created directory the owner-only folder mode.
/// Why:
///     The captured driver creates `logs` with mode `700` without relying on the process umask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(logDir, { recursive: true, mode: 0o700 });
/// ```
use std::fs::DirBuilder;
/// Import the Unix extension trait that states a directory builder's permission bits.
/// What:
///     `DirBuilderExt` is the trait whose `mode` sets the permission bits on a `DirBuilder` before it creates a folder.
/// Why:
///     The driver's log folder builder calls `builder.mode(FOLDER_MODE)`,
///     which does not compile unless this trait is in scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(logDir, { recursive: true, mode: 0o700 });
/// ```
use std::os::unix::fs::DirBuilderExt;

/// Import owned and borrowed filesystem path types.
/// What:
///     `Path` borrows the repository package folder for the snapshot push,
///     and `PathBuf` owns the normalized default log folder.
/// Why:
///     The snapshot push needs a borrowed folder path,
///     and lexical resolution returns an owned path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The guest name a run takes when the command line names none.
/// Why:
///  Every captured and real run of this driver defaults to this guest name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_GUEST_NAME = 'zfs-r7-shutdown-unmount';
/// ```
pub const DEFAULT_GUEST_NAME: &str = "zfs-r7-shutdown-unmount";

/// What:
///  The log folder name a run takes when the command line names none.
/// Why:
///  The default sits beside this package's build folder,
///  as the TypeScript `resolve(import.meta.dirname, '..', 'target', ...)` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_LOG_DIRECTORY_NAME = 'shutdown-unmount-guest-logs';
/// ```
const DEFAULT_LOG_DIRECTORY_NAME: &str = "shutdown-unmount-guest-logs";

/// What:
///  The label the whole-run lifecycle prints in its keep and no-destroy lines.
/// Why:
///  The captured whole-run cases pin this exact prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// label: 'git-policy shutdown-unmount guest'
/// ```
const RUN_LABEL: &str = "git-policy shutdown-unmount guest";

/// What:
///  The five step words this driver knows.
/// Why:
///  A typed enum keeps the dispatch exhaustive and one refusal sentence lists every accepted word in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Step = 'create' | 'prepare' | 'run' | 'destroy' | 'all';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DriverStep {
    /// Create the guest through the shared recipe.
    Create,
    /// Prepare OpenZFS for the guest through the shared recipe.
    Prepare,
    /// Push the snapshot and run the guest arm script.
    Run,
    /// Destroy the guest through the shared recipe,
    /// or print the kept line.
    Destroy,
    /// Create,
    /// prepare,
    /// run and destroy in order through the shared lifecycle.
    All,
}

/// What:
///  Parse one step word or answer the exact unknown-step refusal.
/// Why:
///  The driver validates the step before making the log folder,
///  matching the captured negative paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const step = steps.get(chosen.step);
/// if (step === undefined) throw new GuestDriverError(`unknown step '${chosen.step}'; use ${[...steps.keys()].join(', ')}`);
/// ```
fn parse_step(step: &str) -> Result<DriverStep, GuestScriptRefusal> {
    return match step {
        "create" => Ok(DriverStep::Create),
        "prepare" => Ok(DriverStep::Prepare),
        "run" => Ok(DriverStep::Run),
        "destroy" => Ok(DriverStep::Destroy),
        "all" => Ok(DriverStep::All),
        _ => Err(GuestScriptRefusal::guest_driver(format!(
            "unknown step '{step}'; use create, prepare, run, destroy, all"
        ))),
    };
}

/// What:
///  The resolved default log folder beside this package's build folder.
/// Why:
///  A run naming no `--log-dir` writes to the same folder the TypeScript driver resolves,
///  normalized lexically without touching the filesystem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '..', 'target', 'shutdown-unmount-guest-logs')
/// ```
pub fn default_log_directory() -> Result<String, GuestScriptRefusal> {
    // Join the sibling Git wrapper package's target folder and resolve it lexically.
    let joined: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!("../cli/target/{DEFAULT_LOG_DIRECTORY_NAME}"));
    let resolved: PathBuf = match resolve_path(joined.as_path()) {
        Ok(found) => found,
        Err(error) => return Err(GuestScriptRefusal::plain(error.to_string())),
    };
    return Ok(resolved.to_string_lossy().into_owned());
}

/// What:
///  Make the run's log folder with the owner-only mode.
/// Why:
///  The TypeScript driver makes the folder after validating the step and
///  before starting any step command,
///  and every captured case records the folder's mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
/// ```
fn create_log_directory(log_directory: &str) -> Result<(), GuestScriptRefusal> {
    let mut builder: DirBuilder = DirBuilder::new();
    builder.recursive(true);
    builder.mode(FOLDER_MODE);
    return match builder.create(log_directory) {
        Ok(()) => Ok(()),
        Err(error) => Err(GuestScriptRefusal::plain(error.to_string())),
    };
}

/// What:
///  Create the guest after refusing a name the listing already holds or cannot be read.
/// Why:
///  A listing that failed is not an absent guest,
///  so the create step creates nothing in that case and says the same call is safe to run again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function create({ chosen }) {
///   const listing = await machineListing({ chosen, backend });
///   if (listing.kind === 'unreadable') throw new GuestDriverError(refusalOfAListingThatCouldNotBeRead({ name: chosen.name, listing }));
///   if (listing.kind === 'listed') throw new GuestDriverError(`a guest named ${chosen.name} is already listed; name another with --name`);
///   await recipe({ chosen, step: 'create' });
/// }
/// ```
pub fn create<Runner: ProgramRunner>(
    runner: &mut Runner,
    backend: &GuestBackend,
    chosen: &GuestFacts,
) -> Result<(), GuestScriptRefusal> {
    // Ask the shared listing module through the bridge over this runner.
    let listing: MachineListing = {
        let mut bridge = ProgramRunnerRemoteMachine {
            runner,
        };
        machine_listing(&mut bridge, chosen, backend)
    };
    return match listing {
        // Quote the listing command and its last lines in a guest-driver refusal.
        MachineListing::Unreadable(unreadable) => {
            let message: String =
                refusal_of_a_listing_that_could_not_be_read(chosen.name.as_str(), &unreadable);
            Err(GuestScriptRefusal::guest_driver(message))
        }
        // Refuse a name another guest already holds without asking the recipe.
        MachineListing::Listed => Err(GuestScriptRefusal::guest_driver(format!(
            "a guest named {} is already listed; name another with --name",
            chosen.name
        ))),
        // Ask the recipe to create the guest only when the listing named none.
        MachineListing::NotListed => recipe(runner, chosen, "create", &[], backend),
    };
}

/// What:
///  Prepare a guest with the ZFS recipe.
/// Why:
///  The recipe owns the Ubuntu guest's OpenZFS,
///  Rust toolchain and nextest preparation,
///  and its failure names the step and status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function prepare({ chosen }) {
///   await recipe({ chosen, step: 'prepare' });
/// }
/// ```
pub fn prepare<Runner: ProgramRunner>(
    runner: &mut Runner,
    backend: &GuestBackend,
    chosen: &GuestFacts,
) -> Result<(), GuestScriptRefusal> {
    return recipe(runner, chosen, "prepare", &[], backend);
}

/// What:
///  Destroy the guest a run created.
/// Why:
///  The recipe owns guest destruction and its failure names the step and status,
///  including when it is reported beside the work step's own refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function destroy({ chosen }) {
///   await recipe({ chosen, step: 'destroy' });
/// }
/// ```
pub fn destroy<Runner: ProgramRunner>(
    runner: &mut Runner,
    backend: &GuestBackend,
    chosen: &GuestFacts,
) -> Result<(), GuestScriptRefusal> {
    return recipe(runner, chosen, "destroy", &[], backend);
}

/// What:
///  The four steps of one whole run over the driver runner and package folder.
/// Why:
///  The shared lifecycle runs this step set in order and destroys after a refused preparation or work step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const steps = { create, prepare, work: run, destroy };
/// ```
struct AllSteps<'runner, Runner: ProgramRunner> {
    /// What:
    ///  The borrowed runner every command step uses.
    /// Why:
    ///  The lifecycle and all four steps share one runner across destruction.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const runner = sharedRunner;
    /// ```
    runner: &'runner mut Runner,
    /// What:
    ///  The selected backend for every step.
    /// Why:
    ///  Every `mvm` and recipe command names the run's one backend.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const backend = guestBackend();
    /// ```
    backend: &'runner GuestBackend,
    /// What:
    ///  The package folder the snapshot push copies from.
    /// Why:
    ///  A test can hand a disposable package-shaped tree without touching the checkout's sources.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const packageRoot = resolve(import.meta.dirname, '../../..');
    /// ```
    package_root: &'runner Path,
}

/// What:
///     `impl<Runner: ProgramRunner> GuestRunStepSet for AllSteps<'_, Runner>` supplies the four steps the whole-run
///     lifecycle calls:
///     create,
///     prepare and destroy through the driver's recipe helper,
///     and `work` running the snapshot push and the arm script.
/// Why:
///     The `all` step delegates to that lifecycle so the guest is destroyed even after a refused preparation or arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const steps = { create, prepare, work, destroy };
/// ```
impl<Runner: ProgramRunner> GuestRunStepSet for AllSteps<'_, Runner> {
    /// Run the create step from the shared lifecycle.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await steps.create({ chosen });
    /// ```
    fn create(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        let facts: GuestFacts = GuestFacts {
            name: chosen.name.clone(),
            log_dir: chosen.log_dir.clone(),
        };
        let borrowed_runner: &mut Runner = &mut *self.runner;
        return create(borrowed_runner, self.backend, &facts);
    }

    /// Run the prepare step from the shared lifecycle.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await steps.prepare({ chosen });
    /// ```
    fn prepare(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        let facts: GuestFacts = GuestFacts {
            name: chosen.name.clone(),
            log_dir: chosen.log_dir.clone(),
        };
        let borrowed_runner: &mut Runner = &mut *self.runner;
        return prepare(borrowed_runner, self.backend, &facts);
    }

    /// Run the work step from the shared lifecycle.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await steps.work({ chosen });
    /// ```
    fn work(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        let facts: GuestFacts = GuestFacts {
            name: chosen.name.clone(),
            log_dir: chosen.log_dir.clone(),
        };
        let borrowed_runner: &mut Runner = &mut *self.runner;
        return run(borrowed_runner, self.backend, &facts, self.package_root);
    }

    /// Run the destroy step from the shared lifecycle.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await steps.destroy({ chosen });
    /// ```
    fn destroy(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        let facts: GuestFacts = GuestFacts {
            name: chosen.name.clone(),
            log_dir: chosen.log_dir.clone(),
        };
        let borrowed_runner: &mut Runner = &mut *self.runner;
        return destroy(borrowed_runner, self.backend, &facts);
    }
}

/// What:
///  Run create,
///  prepare,
///  work and destroy in order,
///  destroying even when a step refuses.
/// Why:
///  The shared lifecycle owns the keep-guest line,
///  the no-destroyed-guest line and the destruction-also-failed line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function all({ chosen }) {
///   await runWholeGuestRun({ label: 'git-policy shutdown-unmount guest', chosen, keepGuest: chosen.keepGuest, steps: { create, prepare, work: run, destroy } });
/// }
/// ```
pub fn all<Runner: ProgramRunner, Reporter: GuestRunReporter>(
    runner: &mut Runner,
    backend: &GuestBackend,
    options: &GuestDriverOptions,
    package_root: &Path,
    reporter: &mut Reporter,
) -> Result<(), GuestScriptRefusal> {
    // Name the guest by the options the command line or defaults chose.
    let chosen_run: GuestChosen = GuestChosen {
        name: options.name.clone(),
        log_dir: options.log_dir.clone(),
    };
    let mut steps: AllSteps<'_, Runner> = AllSteps {
        runner,
        backend,
        package_root,
    };
    return run_whole_guest_run(
        RUN_LABEL,
        &chosen_run,
        options.keep_guest,
        &mut steps,
        reporter,
    );
}

/// What:
///  Run one driver command line with the given inherited environment and reporter.
/// Why:
///  The binary and the library tests share one exact order:
///  backend resolution,
///  step validation,
///  log-folder creation,
///  child-environment binding and dispatch.
///  The reporter parameter keeps tests from printing into a shared process's streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const backend = guestBackend();
/// const chosen = guestDriverOptions({ argv, defaultName, defaultLogDir });
/// const step = steps.get(chosen.step);
/// if (step === undefined) throw new GuestDriverError(`unknown step '${chosen.step}'; use ...`);
/// await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
/// await step(chosen);
/// ```
pub fn run_driver<Reporter: GuestRunReporter>(
    argv: &[String],
    inherited_environment: &[(String, String)],
    default_log_dir: &str,
    package_root: &Path,
    reporter: &mut Reporter,
) -> Result<(), GuestScriptRefusal> {
    // Read the environment backend word from the caller's inherited variables.
    let env_word: Option<String> = inherited_environment
        .iter()
        .find(|(name, _value)| return name == GUEST_BACKEND_ENV_VAR)
        .map(|(_name, value)| return value.clone());
    // Read the shared options and resolve the backend from argv and environment.
    let selection = select_guest_cli(
        argv,
        DEFAULT_GUEST_NAME,
        default_log_dir,
        env_word.as_deref(),
    );
    let backend: GuestBackend = match selection.backend {
        Ok(resolved) => resolved,
        Err(error) => {
            return Err(GuestScriptRefusal::plain(error.message().to_owned()));
        }
    };
    let options: GuestDriverOptions = selection.options;
    // Validate the step word before making the log folder.
    let step: DriverStep = parse_step(options.step.as_str())?;
    // Make the run's log folder with the captured owner-only mode.
    create_log_directory(options.log_dir.as_str())?;
    // Build the production runner only after validation and folder creation,
    // matching the TypeScript order in which children trigger CHECK_HOME setup.
    let mut runner: SupervisorProgramRunner =
        match supervisor_runner_from_inherited_environment(inherited_environment) {
            Ok(built) => built,
            Err(error) => return Err(GuestScriptRefusal::plain(error.to_string())),
        };
    // Convert the options into the smaller facts record standalone steps take.
    let chosen: GuestFacts = GuestFacts {
        name: options.name.clone(),
        log_dir: options.log_dir.clone(),
    };
    return match step {
        DriverStep::Create => create(&mut runner, &backend, &chosen),
        DriverStep::Prepare => prepare(&mut runner, &backend, &chosen),
        DriverStep::Run => run(&mut runner, &backend, &chosen, package_root),
        DriverStep::Destroy => destroy(&mut runner, &backend, &chosen),
        DriverStep::All => all(&mut runner, &backend, &options, package_root, reporter),
    };
}
