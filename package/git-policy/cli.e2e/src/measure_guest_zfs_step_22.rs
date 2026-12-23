//! What:
//!  The reusable step 22 guest measurement driver:
//!  its command line,
//!  backend and home resolution,
//!  step dispatch,
//!  log folder creation and whole-run lifecycle.
//! Why:
//!  The TypeScript driver runs one step of the step 22 measurement in one throwaway guest;
//!  the Rust port keeps its options,
//!  ordering,
//!  paths,
//!  output and failure lines over the shared guest operations.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/e2e/zfs-step-22-measurements-guest.ts
//! const chosen = options({ argumentsRead: runArguments({ argv }) });
//! await runTheStep(chosen);
//! ```

/// What:
///  `BTreeMap` stores the process environment with stable key order.
///  Sibling `HashMap` is unordered and a `Vec` would need lookup and duplicate handling.
/// Why:
///  The driver reads `MVM_BACKEND`,
///  `CHECK_HOME`,
///  `HOME` and provider record settings by exact name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const env: Record<string, string> = {};
/// ```
use std::collections::BTreeMap;

/// What:
///  `Path` and `PathBuf` name the package root,
///  provider record folder and log folder.
/// Why:
///  The driver never depends on the process's current directory.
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
///  `Permissions` and `PermissionsExt` set the log folder's explicit owner-only mode.
/// Why:
///  The captured log folder mode is `0700` regardless of the process umask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(chosen.logDir, { recursive: true, mode: 0o700 });
/// ```
use std::os::unix::fs::PermissionsExt;

/// What:
///  The shared option scan reads one step word and the first value of each flag.
/// Why:
///  The captured command line keeps the first occurrence of a flag,
///  ignores unknown flags and lets a last-word flag fall back to its default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { flagWord, runArguments } from './mvm-guest-options.ts';
/// ```
use git_policy_cli_container_tests::guest_options_options::{
    flag_word,
    run_arguments,
};

/// What:
///  The shared backend table and the resolution from the run's word and environment.
/// Why:
///  A run with no backend or an unknown backend refuses before any step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestBackendWordOf, resolveGuestBackend } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
/// What:
///  `guest_backend_word_of` reads the `--backend` word from the argument array,
///  and `resolve_guest_backend` turns that word,
///  or `MVM_BACKEND` when the word is empty,
///  into one backend record or a refusal.
///  Its sibling `GuestBackend` above is the record it answers.
/// Why:
///  the driver reads the word the command line named and resolves it through these two,
///  refusing a missing or unknown backend before any step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestBackendWordOf, resolveGuestBackend } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend_resolution::{
    guest_backend_word_of,
    resolve_guest_backend,
};

/// What:
///  The shared guest facts record and recipe-step operation.
/// Why:
///  The create,
///  prepare and destroy steps are one ZFS guest recipe call each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recipe } from './mvm-guest-host-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::recipe;
/// What:
///  `GuestFacts` is the guest's `mvm` name and its host log folder as one small record.
///  Its sibling `GuestChosen` below carries the same two values inside the chosen-run record.
/// Why:
///  the recipe steps below take this narrower record,
///  copied out of the chosen guest before each call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts } from '@monochromatic-dev/git-policy-cli-container-tests/guest-options-guest-facts';
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;

/// What:
///  The shared whole-run lifecycle and its step and reporter traits.
/// Why:
///  The `all` step destroys the guest after a refused step and reports both failures.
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

/// What:
///  The shared runner seam and chosen guest record.
/// Why:
///  Every driver step runs through one injectable runner over one guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // spawn(program, args)
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// What:
///  `GuestChosen` is the host-side identity of one guest run:
///  the guest name it drives and the folder its host logs land in.
///  Its sibling `GuestFacts` above is the same pair under a narrower name.
/// Why:
///  every step function in this module names the guest and its log folder through this record,
///  and the whole run builds it from the options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-chosen-run';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;

/// What:
///  `GuestScriptRefusal` carries the captured error class name and message.
/// Why:
///  Unknown steps are plain `Error` while recipe and guest-step refusals keep their captured class names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(`unknown step '${step}'; use create, prepare, run, destroy or all`);
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// What:
///  The owner-only folder mode shared with the other guest drivers.
/// Why:
///  The log folder holds guest output and is readable by its owner alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOLDER_MODE = 0o700;
/// ```
use git_policy_cli_container_tests::guest_options_bounds::FOLDER_MODE;

/// What:
///  The step 22 arms session and its label.
/// Why:
///  The `run` and `all` steps run the build,
///  pools,
///  measurement and holder scan in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await buildInGuest({ chosen, home });
/// ```
use crate::measure_guest_zfs_step_22_arms::Step22GuestSession;

/// What:
///  The fixed label and default guest name of the step 22 driver.
/// Why:
///  The captured whole-run failure lines and default flags carry these words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const defaultGuestName = 'zfs-step-22-measurements';
/// ```
use crate::measure_guest_zfs_step_22_constants::{
    DEFAULT_GUEST_NAME,
    DRIVER_LABEL,
};

/// What:
///  The check-home resolver and virtual provider record folder.
/// Why:
///  The driver turns its environment into one guest home and provider store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const home = await theHomeAGuestDriverReadsTheShareUnder();
/// ```
use crate::guest_check_home::resolve_guest_home;
/// What:
///  `provider_records_directory` names the folder holding the virtual provider's records for the resolved guest home.
///  Its sibling `resolve_guest_home` above is the home that folder sits under.
/// Why:
///  the session this module builds stores both the home and that records folder,
///  which the backend word lookup reads for a virtual-provider guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// providerRecordsDirectory(home)
/// ```
use crate::measure_guest_zfs_step_22_environment::provider_records_directory;

/// What:
///  The three values the step 22 command line names:
///  step,
///  guest name and log folder.
///  All fields own `String` text because the record outlives the argv slice.
/// Why:
///  The driver dispatches on the step and names its guest and logs by the other two fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Options = { readonly step: string; readonly name: string; readonly logDir: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Step22Options {
    /// The step word the command line gave,
    /// empty when it gave none.
    pub step: String,
    /// The guest name,
    /// or the captured default when no `--name` word held a value.
    pub name: String,
    /// The log folder,
    /// or the captured default when no `--log-dir` word held a value.
    pub log_dir: String,
}

/// What:
///  The host facts one driver invocation reads before its first step.
///  Every field owns its value because a run keeps them across its steps.
/// Why:
///  The bin supplies the process environment and checkout root while tests supply disposable equivalents.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = options({ argumentsRead: runArguments({ argv }) });
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Step22DriverConfig {
    /// The guest name used when no `--name` word holds a value.
    pub default_name: String,
    /// The log folder used when no `--log-dir` word holds a value.
    pub default_log_dir: String,
    /// The repository package folder whose crates a snapshot copies.
    pub package_root: PathBuf,
    /// The account home for the virtual provider store and `HOME` fallback.
    pub process_home: String,
    /// The process environment the driver reads.
    pub environment: BTreeMap<String, String>,
}

/// What:
///  Parse the step 22 driver's command line with the shared flag scan.
///  `argv` is borrowed and the defaults are borrowed texts;
///  the returned record owns its three words.
/// Why:
///  The capture pins first-occurrence flag values,
///  unknown-flag tolerance and valueless trailing flags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const read = runArguments({ argv });
/// return { step: read.step, name: read.values.get('--name') ?? defaultName, logDir: read.values.get('--log-dir') ?? defaultLogDir };
/// ```
pub fn parse_driver_options(
    argv: &[String],
    default_name: &str,
    default_log_dir: &str,
) -> Step22Options {
    // Scan the command line with the shared first-occurrence rule.
    // Why: The step and both flags use the same scan as every guest driver.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = runArguments({ argv });
    // ```
    let read = run_arguments(argv);
    // Read the guest name or the caller's default.
    // Why: A line that names no guest keeps the captured default name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = flagWord({ read, flag: '--name', fallback: defaultName });
    // ```
    let name: String = flag_word(&read, "--name", default_name);
    // Read the log folder or the caller's default.
    // Why: A line that names no folder keeps the captured default folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const logDir = flagWord({ read, flag: '--log-dir', fallback: defaultLogDir });
    // ```
    let log_dir: String = flag_word(&read, "--log-dir", default_log_dir);
    // Return the three parsed values.
    // Why: The driver dispatches on step and names the guest and logs by the rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { step: read.step, name, logDir };
    // ```
    return Step22Options {
        step: read.step.clone(),
        name,
        log_dir,
    };
}

/// What:
///  Resolve the backend from the run's `--backend` word or `MVM_BACKEND`.
///  `argv` borrows the command line and `env_word` borrows the variable value;
///  the answer owns the backend record or the plain refusal.
/// Why:
///  A run that names no backend or an unknown backend refuses before any step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// guestBackend();
/// ```
pub fn resolve_driver_backend(
    argv: &[String],
    env_word: Option<&str>,
) -> Result<GuestBackend, GuestScriptRefusal> {
    // Read the explicit backend flag word from the command line.
    // Why: An explicit word wins over the environment,
    // except an empty word falls through.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const word = guestBackendWordOf({ argv });
    // ```
    let backend_word: String = guest_backend_word_of(argv);
    // Pass absent word as no explicit word and keep an empty word as empty.
    // Why: The shared resolver treats empty explicit text as absent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const raw = word === '' ? undefined : word;
    // ```
    let raw: Option<&str> = if backend_word.is_empty() {
        None
    } else {
        Some(backend_word.as_str())
    };
    // Resolve the backend or report the captured plain error.
    // Why: Both the missing-kind and unknown-kind refusals name the choices.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return resolveGuestBackend({ raw, env: { MVM_BACKEND: envWord } });
    // ```
    return match resolve_guest_backend(raw, env_word) {
        // A known backend word yields the full backend record.
        // Why: Every step reads its words and hostname rule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return backend;
        // ```
        Ok(backend) => Ok(backend),
        // A refused word becomes the plain error the driver throws at import.
        // Why: The captured rejection class is `Error` with the shared message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(error.message);
        // ```
        Err(error) => Err(GuestScriptRefusal::plain(error.message().to_owned())),
    };
}

/// What:
///  The log folder the driver uses when the command line names none.
///  `package_root` borrows the repository package folder and the answer owns the resolved folder text.
/// Why:
///  The TypeScript default resolves beside the driver module into the CLI package's `target/step-22-guest-logs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '..', 'target/step-22-guest-logs');
/// ```
pub fn default_driver_log_folder(package_root: &Path) -> String {
    // Join the captured relative default below the package root.
    // Why: The resolved path is independent of the process's current directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const logDir = resolve(packageRoot, 'git-policy/cli/target/step-22-guest-logs');
    // ```
    let folder: PathBuf = package_root
        .join("git-policy")
        .join("cli")
        .join("target")
        .join("step-22-guest-logs");
    return folder.to_string_lossy().into_owned();
}

/// What:
///  The repository package folder above this crate's manifest.
/// Why:
///  The production CLI resolves the snapshot source root and default log
///  folder from the checkout the crate was built in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '../../..');
/// ```
pub fn checkout_package_root() -> Result<PathBuf, GuestScriptRefusal> {
    // Read the compile-time crate folder.
    // Why: The binary is started from any current directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const here = import.meta.dirname;
    // ```
    let crate_folder: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    // Climb above `package/git-policy/cli.e2e` to the `package` folder.
    // Why: Wrapper snapshot entries are relative to that package root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const packageRoot = resolve(here, '../..');
    // ```
    let ancestors: Option<&Path> = crate_folder.ancestors().nth(2);
    return match ancestors {
        // Keep the package root as an owned path.
        // Why: The caller stores it in the driver configuration.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return packageRoot;
        // ```
        Some(found) => Ok(found.to_path_buf()),
        // Report a layout that lacks the package ancestor.
        // Why: A wrong build layout cannot resolve a snapshot source root.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('the package folder above this crate could not be found');
        // ```
        None => Err(GuestScriptRefusal::plain(String::from(
            "the package folder above this crate could not be found",
        ))),
    };
}

/// What:
///  Make or adopt the run's log folder with owner-only mode for a new folder.
///  `log_dir` borrows the path text and errors become plain refusals.
/// Why:
///  Every step but an unknown step creates this folder before its first command runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(chosen.logDir, { recursive: true, mode: 0o700 });
/// ```
fn ensure_log_folder(log_dir: &str) -> Result<(), GuestScriptRefusal> {
    // Remember whether the folder already stood before creation.
    // Why: Node's recursive mkdir leaves an existing folder's mode unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const existed = existsSync(logDir);
    // ```
    let folder_path: &Path = Path::new(log_dir);
    let existed: bool = folder_path.exists();
    // Create the folder and missing parents.
    // Why: The recipe and every guest step write their logs there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(folder_path, { recursive: true });
    // ```
    if let Err(error) = std::fs::create_dir_all(folder_path) {
        return Err(GuestScriptRefusal::plain(error.to_string()));
    }
    if !existed {
        // Give a fresh folder the captured owner-only mode.
        // Why: Another account may not read the run's guest logs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await chmod(folder_path, 0o700);
        // ```
        if let Err(error) = std::fs::set_permissions(
            folder_path,
            std::fs::Permissions::from_mode(FOLDER_MODE),
        ) {
            return Err(GuestScriptRefusal::plain(error.to_string()));
        }
    }
    return Ok(());
}

/// What:
///  Build the shared guest facts record from a chosen guest.
///  `chosen` is borrowed and the answer owns copies of its two fields.
/// Why:
///  The shared recipe and snapshot helpers take that smaller record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = { name: options.name, logDir: options.logDir };
/// ```
fn facts_of(chosen: &GuestChosen) -> GuestFacts {
    return GuestFacts {
        name: chosen.name.clone(),
        log_dir: chosen.log_dir.clone(),
    };
}

/// What:
///  The four whole-run steps the `all` command performs.
///  `runner` and `session` are borrowed mutable references because the
///  lifecycle owns the step order while the runner records calls.
/// Why:
///  The shared whole-run helper destroys the guest after a refused preparation
///  or work step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const steps = { create, prepare, work: run, destroy };
/// ```
struct Step22WholeRunSteps<'run, Runner: ProgramRunner> {
    /// The shared runner every recipe and guest command uses.
    runner: &'run mut Runner,
    /// The guest session whose arms the work step runs.
    session: &'run mut Step22GuestSession,
}

/// What:
///  This `impl` block gives `Step22WholeRunSteps` the shared recipe call its `create`,
///  `prepare` and `destroy` steps need,
///  which turns the chosen guest into the recipe's facts record and runs one recipe step word visibly.
/// Why:
///  create,
///  prepare and destroy differ only in that word,
///  so one helper serves all three.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recipe({ chosen: { name: chosen.name, logDir: chosen.logDir }, step, backend: session.backend });
/// ```
impl<Runner: ProgramRunner> Step22WholeRunSteps<'_, Runner> {
    /// What:
    ///  Run one recipe step for the chosen guest.
    ///  `step` and `chosen` are borrowed and the answer is unit or a refusal.
    /// Why:
    ///  Create,
    ///  prepare and destroy differ only in their recipe step word.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await recipe({ chosen, step });
    /// ```
    fn recipe_step(
        &mut self,
        step: &str,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // Copy the guest facts the shared recipe helper takes.
        // Why: The recipe writes the guest name and log folder into its words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const facts = { name: chosen.name, logDir: chosen.logDir };
        // ```
        let facts: GuestFacts = facts_of(chosen);
        // Run the recipe step visibly under the shared recipe bound.
        // Why: The recipe owns guest creation,
        // preparation and destruction.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return await recipe({ chosen: facts, step, backend: session.backend });
        // ```
        return recipe(
            self.runner,
            &facts,
            step,
            &[],
            &self.session.backend,
        );
    }
}

/// What:
///  This `impl` block makes `Step22WholeRunSteps` a `GuestRunStepSet`:
///  `create`,
///  `prepare` and `destroy` run their one recipe step,
///  and `work` runs the session's measurement arms.
/// Why:
///  the shared lifecycle owns the order and the destroy-on-failure rule,
///  so this module only says what the four steps do for this guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const steps: GuestRunStepSet = {
///   create: (chosen) => recipe_step('create', chosen),
///   prepare: (chosen) => recipe_step('prepare', chosen),
///   work: (chosen) => runTheArms(chosen),
///   destroy: (chosen) => recipe_step('destroy', chosen),
/// };
/// ```
impl<Runner: ProgramRunner> GuestRunStepSet for Step22WholeRunSteps<'_, Runner> {
    /// What:
    ///  Create the guest through the recipe.
    /// Why:
    ///  Only a refused create leaves nothing to destroy.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// create: createTheGuest
    /// ```
    fn create(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        return self.recipe_step("create", chosen);
    }

    /// What:
    ///  Prepare the guest's OpenZFS,
    ///  Rust toolchain and nextest through the recipe.
    /// Why:
    ///  The arms need those tools inside the guest.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// prepare: prepareTheGuest
    /// ```
    fn prepare(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        return self.recipe_step("prepare", chosen);
    }

    /// What:
    ///  Run the four measurement arms in order.
    /// Why:
    ///  The `all` step's work is the driver's `run` step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// work: runAndMeasure
    /// ```
    fn work(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        return self.session.run_arms(self.runner, chosen);
    }

    /// What:
    ///  Destroy the guest through the recipe.
    /// Why:
    ///  The whole-run lifecycle destroys the guest after a refused step too.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// destroy: destroyTheGuest
    /// ```
    fn destroy(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        return self.recipe_step("destroy", chosen);
    }
}

/// What:
///  Run one resolved driver command over a guest session.
///  `options` holds the resolved command words and the session owns the backend and home;
///  `runner` and `reporter` are mutable shared state.
/// Why:
///  Both the bin and tests dispatch through one function,
///  preserving validation first and folder creation second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const step = steps.get(chosen.step);
/// if (step === undefined) throw new Error(`unknown step '${chosen.step}'; use create, prepare, run, destroy or all`);
/// await mkdir(chosen.logDir, { recursive: true, mode: 0o700 });
/// await step(chosen);
/// ```
pub fn run_driver_after_resolution<Runner: ProgramRunner, Reporter: GuestRunReporter>(
    options: &Step22Options,
    backend: GuestBackend,
    guest_home: String,
    provider_records: PathBuf,
    package_root: &Path,
    runner: &mut Runner,
    reporter: &mut Reporter,
) -> Result<(), GuestScriptRefusal> {
    // Check the step word before creating anything.
    // Why: An unknown step throws before the log folder exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const step = steps.get(chosen.step);
    // if (step === undefined) throw new Error(`unknown step '${chosen.step}'; ...`);
    // ```
    let known: bool = matches!(
        options.step.as_str(),
        "create" | "prepare" | "run" | "destroy" | "all"
    );
    if !known {
        return Err(GuestScriptRefusal::plain(format!(
            "unknown step '{}'; use create, prepare, run, destroy or all",
            options.step
        )));
    }
    // Create the run's log folder after validation.
    // Why: A known step writes its recipe,
    // step scripts and pulled logs there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(chosen.logDir, { recursive: true, mode: 0o700 });
    // ```
    ensure_log_folder(options.log_dir.as_str())?;
    // Build the chosen guest record every step and arm names.
    // Why: The recipe and guest scripts take the name and log folder pair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chosen = { name: options.name, logDir: options.logDir };
    // ```
    let chosen: GuestChosen = GuestChosen {
        name: options.name.clone(),
        log_dir: options.log_dir.clone(),
    };
    // Build the guest session shared by the run and all paths.
    // Why: The session holds the resolved backend,
    // guest home,
    // provider records folder,
    // snapshot root and prepared-guest state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // backend and home are captured by the arm modules
    // ```
    let mut session: Step22GuestSession = Step22GuestSession::new(
        backend,
        guest_home,
        provider_records,
        package_root.to_path_buf(),
    );
    // Dispatch the known step word.
    // Why: Each step names the same guest and log folder but different work.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await step(chosen);
    // ```
    match options.step.as_str() {
        // Create the guest through the recipe.
        // Why: The driver's create step is one recipe call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await recipe({ chosen, step: 'create' });
        // ```
        "create" => {
            let facts: GuestFacts = facts_of(&chosen);
            return recipe(runner, &facts, "create", &[], &session.backend);
        }
        // Prepare the guest through the recipe.
        // Why: The driver's prepare step is one recipe call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await recipe({ chosen, step: 'prepare' });
        // ```
        "prepare" => {
            let facts: GuestFacts = facts_of(&chosen);
            return recipe(runner, &facts, "prepare", &[], &session.backend);
        }
        // Destroy the guest through the recipe.
        // Why: The driver's destroy step is one recipe call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await recipe({ chosen, step: 'destroy' });
        // ```
        "destroy" => {
            let facts: GuestFacts = facts_of(&chosen);
            return recipe(runner, &facts, "destroy", &[], &session.backend);
        }
        // Run the build,
        // pools,
        // measurement and holder scan.
        // Why: The driver's run step performs all four arms in order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await run(chosen);
        // ```
        "run" => return session.run_arms(runner, &chosen),
        // Create,
        // prepare,
        // work and destroy,
        // destroying even after a refusal.
        // Why: The driver's all step owns the whole guest lifecycle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await all(chosen);
        // ```
        "all" => {
            let mut steps = Step22WholeRunSteps {
                runner,
                session: &mut session,
            };
            return run_whole_guest_run(
                DRIVER_LABEL,
                &chosen,
                false,
                &mut steps,
                reporter,
            );
        }
        // The known check above makes every other word unreachable.
        // Why: Keep the branch explicit rather than silently dropping an option.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`unknown step '${options.step}'; ...`);
        // ```
        other => {
            return Err(GuestScriptRefusal::plain(format!(
                "unknown step '{other}'; use create, prepare, run, destroy or all"
            )));
        }
    }
}

/// What:
///  Resolve the driver's inputs and run one step.
///  `argv` and `config` are borrowed;
///  `runner` and `reporter` are mutable shared state.
/// Why:
///  This is the reusable entry the bin and the caller tests invoke.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const backend = guestBackend();
/// const home = await theHomeAGuestDriverReadsTheShareUnder();
/// const chosen = options({ argumentsRead: runArguments({ argv }) });
/// await runTheStep(chosen);
/// ```
pub fn run_driver<Runner: ProgramRunner, Reporter: GuestRunReporter>(
    argv: &[String],
    config: &Step22DriverConfig,
    runner: &mut Runner,
    reporter: &mut Reporter,
) -> Result<(), GuestScriptRefusal> {
    // Resolve the backend first, as the imported arm modules do at load time.
    // Why: A missing or unknown backend refuses before the check home is made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const backend = guestBackend();
    // ```
    let backend: GuestBackend = resolve_driver_backend(
        argv,
        config.environment.get("MVM_BACKEND").map(String::as_str),
    )?;
    // Resolve the guest home next,
    // creating the check home tree when `CHECK_HOME` names one.
    // Why: The TypeScript driver reads its home after its imports.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = await theHomeAGuestDriverReadsTheShareUnder();
    // ```
    let guest_home: String = resolve_guest_home(&config.environment)?;
    // Parse the step and its shared flags after that.
    // Why: The captured unknown-step case still creates the check home first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chosen = options({ argumentsRead: runArguments({ argv }) });
    // ```
    let options: Step22Options = parse_driver_options(
        argv,
        config.default_name.as_str(),
        config.default_log_dir.as_str(),
    );
    // Build the provider records folder from the account home and override.
    // Why: A virtual provider hostname reads its record from that folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // providerRecordsFolder();
    // ```
    let records_directory: PathBuf = provider_records_directory(
        config.process_home.as_str(),
        config
            .environment
            .get("MVM_PROVIDER_RECORDS_DIR")
            .map(String::as_str),
    );
    // Run the resolved step.
    // Why: Dispatch and folder creation live in one shared path for bin and tests.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runTheStep(chosen);
    // ```
    return run_driver_after_resolution(
        &options,
        backend,
        guest_home,
        records_directory,
        config.package_root.as_path(),
        runner,
        reporter,
    );
}

/// What:
///  The default guest name for the production CLI.
/// Why:
///  The bin and tests share the captured default word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// defaultGuestName;
/// ```
pub fn default_guest_name() -> String {
    return DEFAULT_GUEST_NAME.to_owned();
}
