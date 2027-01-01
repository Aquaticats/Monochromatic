//! What:
//!  The reusable deferred-origin guest driver behind the `check_guest_deferred_origin` executable.
//! Why:
//!  The TypeScript driver validates its step and backend,
//!  makes its log folder,
//!  runs one recipe step or the whole create,
//!  prepare,
//!  run and destroy order,
//!  and reports the first refusal after destruction.
//!  This module keeps that order and its messages over the shared guest operations.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const backend = guestBackend();
//! const chosen = guestDriverOptions({ argv, defaultName: 'deferred-origin-check', defaultLogDir });
//! const step = steps[chosen.step];
//! if (step === undefined) throw new Error(`unknown step '${chosen.step}'; use create, prepare, run, destroy or all`);
//! await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
//! await step(chosen);
//! ```

/// Import `Path` and `PathBuf` for the package root and default log folder.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one (siblings
///     `String` are text without path-parent handling).
/// Why:
///     The snapshot source root and default log folder are built from this
///     crate's manifest folder without depending on the current directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import `DirBuilder` and its Unix mode extension.
/// What:
///     `DirBuilder` creates the log folder recursively and `DirBuilderExt::mode`
///     states its permission bits (sibling `create_dir_all` takes no mode).
/// Why:
///     The driver makes its log folder with the shared owner-only mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir } from 'node:fs/promises';
/// ```
use std::fs::DirBuilder;
/// Import the Unix extension trait that states a directory builder's permission bits.
/// What:
///     `DirBuilderExt` is the trait whose `mode` sets the permission bits on a `DirBuilder` before it creates a folder;
///     plain `std::fs::create_dir_all` takes no mode.
/// Why:
///     `make_log_folder` builds its folder with `FOLDER_MODE`,
///     which needs this trait in scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(path, { recursive: true, mode: 0o700 });
/// ```
use std::os::unix::fs::DirBuilderExt;

/// Import the shared folder mode and chosen guest record.
/// What:
///     `FOLDER_MODE` is `0700` and `GuestChosen` holds the name and log folder
///     (sibling `GuestFacts` adds no extra field but is for host commands).
/// Why:
///     The log folder gets the same mode and the steps receive one chosen record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FOLDER_MODE } from './mvm-guest-bounds.ts';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::FOLDER_MODE;
/// Import the chosen guest name and log folder record.
/// What:
///     `GuestChosen` holds the guest's name and the log folder,
///     the values every step names its guest and logs by.
/// Why:
///     `run_deferred_origin_command` builds one such record for the steps it dispatches,
///     and `DeferredOriginRunSteps` hands it to the shared lifecycle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;

/// Import the shared whole-run lifecycle,
/// its step and reporter traits.
/// What:
///     `run_whole_guest_run` runs create,
/// prepare,
/// work and destroy in order;
///     `GuestRunStepSet` supplies the four steps;
/// `GuestRunReporter` receives keep,
/// no-destroy and destruction-failed lines.
/// Why:
///     The TypeScript `all` step delegates the same lifecycle and its destruction rules.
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

/// Import the shared runner seam,
/// backend record and guest refusal.
/// What:
///     `ProgramRunner` runs step commands;
/// `GuestBackend` selects `mvm` words
///     and hostname rule;
/// `GuestScriptRefusal` carries the refusal name and sentence.
/// Why:
///     Every step takes the injected runner and resolved backend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackend } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the resolved guest backend record.
/// What:
///     `GuestBackend` names the backend,
///     its `mvm` argument words,
///     its hostname rule and the account its root words run as.
/// Why:
///     `run_deferred_origin_command` resolves one and passes it to every step and to the whole-run step set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackend } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
/// Import the typed refusal every guest helper returns.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     `run_deferred_origin_command` and the step set answer `Result<_, GuestScriptRefusal>`,
///     so a backend refusal,
///     an unknown step or a failed step reaches the caller with the class and words the ported tests assert.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error("unknown step 'no-such-step'; use create, prepare, run, destroy or all");
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// Import the shared-folder preparation state the run step passes on.
/// What:
///     `PreparedGuests` remembers guests whose shared folder was already asked
///     for (sibling `ensure_guest_shared_folder` performs the one command).
/// Why:
///     One process prepares a guest once however many pushes a run makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prepared = new Set<string>();
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;

/// Import this driver's command parser and conversion.
/// What:
///     `DeferredOriginCommand` holds the clap flags;
/// `options_from_command` and `backend_from_command` convert them.
/// Why:
///     The executable and tests share one parsing and validation path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestDriverOptions } from './mvm-guest-options.ts';
/// ```
use crate::check_guest_deferred_origin_command::{
    DeferredOriginCommand,
    backend_from_command,
    options_from_command,
};
/// Import the record the process environment facts are read into.
/// What:
///     `DeferredOriginEnvironment` owns the optional `MVM_BACKEND` word,
///     the account home folder and the optional `MVM_PROVIDER_RECORDS_DIR` word,
///     and resolves a virtual provider's record through them.
/// Why:
///     The command takes that record instead of reading the process itself,
///     so tests supply a disposable home and override without changing process variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { DeferredOriginEnvironment } from './check-guest-deferred-origin-environment.ts';
/// ```
use crate::check_guest_deferred_origin_environment::DeferredOriginEnvironment;
/// Import the two step functions the command dispatches to.
/// What:
///     `run_recipe_step` runs one ZFS guest recipe step (create,
///     prepare or destroy);
///     `run_deferred_origin_arm` removes and fills the snapshot folder,
///     pushes it,
///     builds and runs the guest arm and judges its pulled log.
/// Why:
///     `run_deferred_origin_command` calls the first for the three recipe steps and the second for the `run` step and the
///     `all` lifecycle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runDeferredOriginArm, runRecipeStep } from './check-guest-deferred-origin-run.ts';
/// ```
use crate::check_guest_deferred_origin_run::{
    run_deferred_origin_arm,
    run_recipe_step,
};

/// The guest name a line that names none asks for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// defaultName: 'deferred-origin-check';
/// ```
pub const DEFAULT_NAME: &str = "deferred-origin-check";

/// How the whole run names itself in its keep and refusal lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// label: 'deferred origin check guest';
/// ```
pub const RUN_LABEL: &str = "deferred origin check guest";

/// The steps this driver knows,
/// and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const steps = { create, prepare, run, destroy, all };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeferredOriginStep {
    /// Create the guest.
    Create,
    /// Prepare the guest with OpenZFS and the Rust toolchain.
    Prepare,
    /// Push the snapshot and run the deferred-origin arm.
    Run,
    /// Destroy the guest.
    Destroy,
    /// Create,
    /// prepare,
    /// run and destroy in order.
    All,
}

/// What:
///     `impl DeferredOriginStep` gives the step enum its one lookup:
///     `of(word)` maps a command word to the step it names
///     or answers `None` for any other word.
/// Why:
///     `run_deferred_origin_command` refuses a word outside the five steps with the exact TypeScript sentence before it
///     makes any log folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const step = steps[chosen.step];
/// ```
impl DeferredOriginStep {
    /// What:
    ///  The known step one command word names,
    ///  or `None` for any other word;
    ///  `Option<DeferredOriginStep>` carries absence (sibling `Result` would add an unused error channel).
    /// Why:
    ///  A command word outside the five steps is refused with the exact
    ///  TypeScript sentence before any log folder is made.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const step = steps[chosen.step];
    /// ```
    pub fn of(word: &str) -> Option<DeferredOriginStep> {
        // What: Match each of the five command words to its step.
        // Why:  The table is closed and any other word stays unknown.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (word) { case 'create': return Create; ... default: return undefined; }
        // ```
        return match word {
            "create" => Some(DeferredOriginStep::Create),
            "prepare" => Some(DeferredOriginStep::Prepare),
            "run" => Some(DeferredOriginStep::Run),
            "destroy" => Some(DeferredOriginStep::Destroy),
            "all" => Some(DeferredOriginStep::All),
            _other => None,
        };
    }
}

/// The folder the driver writes its logs in when `--log-dir` is absent.
///
/// The TypeScript driver resolves `../target/deferred-origin-guest-logs`
/// from its own `e2e` folder inside `package/git-policy/cli`,
/// so the path is built from this crate's manifest folder beside that package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '..', 'target', 'deferred-origin-guest-logs');
/// ```
pub fn default_log_dir() -> String {
    // What: Take this crate's manifest folder.
    // Why:  The path must not depend on the process's current directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const manifest = import.meta.dirname;
    // ```
    let manifest: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    // What: Take the sibling Git policy package folder and its target path.
    // Why:  The TypeScript default sits in the wrapper package's target folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return resolve(manifest, '../cli/target/deferred-origin-guest-logs');
    // ```
    return match manifest.parent() {
        Some(git_policy) => git_policy
            .join("cli")
            .join("target")
            .join("deferred-origin-guest-logs")
            .to_string_lossy()
            .into_owned(),
        None => String::from("target/deferred-origin-guest-logs"),
    };
}

/// The repository's `package` folder found from this crate's manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '../../..');
/// ```
pub fn package_root_of_this_crate() -> PathBuf {
    // What: Take the manifest folder's second ancestor.
    // Why:  `package/git-policy/cli.e2e` climbs to `package`, the root the
    //       wrapper snapshot entries are relative to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // resolve(manifest, '../..');
    // ```
    let manifest: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    return match manifest.ancestors().nth(2) {
        Some(package_root) => package_root.to_path_buf(),
        None => manifest.to_path_buf(),
    };
}

/// Make the run's log folder with the shared owner-only mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
/// ```
fn make_log_folder(path: &str) -> Result<(), GuestScriptRefusal> {
    // What: Build one recursive directory builder with the shared mode.
    // Why:  The log folder is owner-only and absent parents are made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const options = { recursive: true, mode: FOLDER_MODE };
    // ```
    let mut builder: DirBuilder = DirBuilder::new();
    builder.recursive(true);
    let mode: u32 = FOLDER_MODE;
    builder.mode(mode);
    // What: Create the folder and map a filesystem refusal to a plain Error.
    // Why:  The TypeScript driver throws the mkdir error before any step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { await mkdir(path, options); } catch (error) { throw error; }
    // ```
    return match builder.create(path) {
        Ok(()) => Ok(()),
        Err(error) => Err(GuestScriptRefusal::plain(error.to_string())),
    };
}

/// What:
///  The four steps of one `all` run over the driver's runner context.
///  `Runner` is a type parameter so the production supervisor and a scripted
///  runner both fit (siblings concrete runner structs would fix one).
/// Why:
///  The shared lifecycle calls these four steps in order and destroys the guest after a refused preparation or arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const steps = { create, prepare, work: run, destroy };
/// ```
struct DeferredOriginRunSteps<'scope, Runner: ProgramRunner> {
    /// The runner every host and guest command uses.
    runner: &'scope mut Runner,
    /// The backend every command selects.
    backend: &'scope GuestBackend,
    /// The package folder whose wrapper snapshot is copied.
    package_root: &'scope Path,
    /// The process facts used for a virtual provider's hostname.
    environment: &'scope DeferredOriginEnvironment,
    /// The guests whose shared folder was already prepared.
    prepared: &'scope mut PreparedGuests,
}

/// What:
///     `impl<Runner: ProgramRunner> GuestRunStepSet for DeferredOriginRunSteps<'_, Runner>` supplies the four steps the
///     shared whole-run lifecycle calls:
///     create,
///     prepare,
///     `work` (the arm) and destroy,
///     each through the run's runner,
///     backend and prepared state.
/// Why:
///     The lifecycle can then run create,
///     prepare,
///     work and destroy in order and still destroy the guest after a refused preparation or arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const steps = { create, prepare, work: run, destroy };
/// ```
impl<Runner: ProgramRunner> GuestRunStepSet for DeferredOriginRunSteps<'_, Runner> {
    /// Create the guest through the shared recipe step.
    fn create(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        return run_recipe_step(self.runner, self.backend, chosen, "create");
    }

    /// Prepare the guest through the shared recipe step.
    fn prepare(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        return run_recipe_step(self.runner, self.backend, chosen, "prepare");
    }

    /// Push the snapshot and run the deferred-origin arm.
    fn work(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        return run_deferred_origin_arm(
            self.runner,
            self.backend,
            chosen,
            self.package_root,
            self.environment,
            self.prepared,
        );
    }

    /// Destroy the guest through the shared recipe step.
    fn destroy(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        return run_recipe_step(self.runner, self.backend, chosen, "destroy");
    }
}

/// Run one parsed deferred-origin command and return its first refusal.
///
/// The log folder is made only after the backend and step validate,
/// matching the TypeScript module's module-level backend read and step lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const backend = guestBackend();
/// const chosen = guestDriverOptions({ argv, defaultName, defaultLogDir });
/// const step = steps[chosen.step];
/// if (step === undefined) throw new Error(...);
/// await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
/// await step(chosen);
/// ```
pub fn run_deferred_origin_command<Runner: ProgramRunner, Reporter: GuestRunReporter>(
    command: &DeferredOriginCommand,
    environment: &DeferredOriginEnvironment,
    default_log_dir: &str,
    package_root: &Path,
    runner: &mut Runner,
    reporter: &mut Reporter,
) -> Result<(), GuestScriptRefusal> {
    // What: Read the shared step, name, log folder and keep flag.
    // Why:  Every later branch reads these chosen values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chosen = guestDriverOptions({ argv, defaultName: DEFAULT_NAME, defaultLogDir: defaultLogDir });
    // ```
    let options = options_from_command(command, DEFAULT_NAME, default_log_dir);
    // What: Resolve the backend before the step word is checked.
    // Why:  The TypeScript module resolves its backend while loading and
    //       refuses a missing or unknown word before an unknown step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const backend = resolveGuestBackend(...);
    // ```
    let backend: GuestBackend =
        match backend_from_command(command, environment.backend_env.as_deref()) {
            Ok(resolved) => resolved,
            Err(error) => {
                return Err(GuestScriptRefusal::plain(error.message().to_owned()));
            }
        };
    // What: Match the step word against the five known steps.
    // Why:  Any other word earns the exact plain-Error refusal before the log
    //       folder is made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const step = steps[chosen.step];
    // if (step === undefined) throw new Error(`unknown step '${chosen.step}'; use create, prepare, run, destroy or all`);
    // ```
    let step: DeferredOriginStep = match DeferredOriginStep::of(options.step.as_str()) {
        Some(found) => found,
        None => {
            return Err(GuestScriptRefusal::plain(format!(
                "unknown step '{}'; use create, prepare, run, destroy or all",
                options.step
            )));
        }
    };
    // What: Make the log folder after validation succeeded.
    // Why:  A refused command line leaves no folder behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
    // ```
    make_log_folder(options.log_dir.as_str())?;
    // What: Build the smaller chosen guest record for every step.
    // Why:  The shared script helpers take name and log folder alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // chosen itself carries name and logDir
    // ```
    let chosen: GuestChosen = GuestChosen {
        name: options.name.clone(),
        log_dir: options.log_dir.clone(),
    };
    // What: Keep one shared-folder preparation state for this invocation.
    // Why:  A guest's folder is prepared once per process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // module-level prepared Set
    // ```
    let mut prepared: PreparedGuests = PreparedGuests::new();
    // What: Dispatch on the step and return its first refusal.
    // Why:  Each single step runs one command; `all` uses the shared lifecycle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await step(chosen);
    // ```
    return match step {
        DeferredOriginStep::Create => run_recipe_step(runner, &backend, &chosen, "create"),
        DeferredOriginStep::Prepare => run_recipe_step(runner, &backend, &chosen, "prepare"),
        DeferredOriginStep::Destroy => run_recipe_step(runner, &backend, &chosen, "destroy"),
        DeferredOriginStep::Run => run_deferred_origin_arm(
            runner,
            &backend,
            &chosen,
            package_root,
            environment,
            &mut prepared,
        ),
        DeferredOriginStep::All => {
            // What: Build the four-step set the shared lifecycle calls.
            // Why:  Destruction still runs after a refused prepare or work.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const steps = { create, prepare, work: run, destroy };
            // ```
            let mut steps: DeferredOriginRunSteps<'_, Runner> = DeferredOriginRunSteps {
                runner,
                backend: &backend,
                package_root,
                environment,
                prepared: &mut prepared,
            };
            // What: Run the whole lifecycle and report with the caller's
            // reporter.
            // Why:  Keep-guest and multiple failure lines stay the shared one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await runWholeGuestRun({ label: RUN_LABEL, chosen, keepGuest, steps });
            // ```
            return run_whole_guest_run(
                RUN_LABEL,
                &chosen,
                options.keep_guest,
                &mut steps,
                reporter,
            );
        }
    };
}
