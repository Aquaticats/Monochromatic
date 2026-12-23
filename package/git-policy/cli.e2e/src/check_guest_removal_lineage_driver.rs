//! What:
//!  Shared driver values and the simple create,
//!  prepare and destroy steps of the removal-lineage guest driver.
//! Why:
//!  Every step reads the same guest name default,
//!  log folder default and timeouts,
//!  and the recipe steps share one binding to the guest host-command helpers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const DEFAULT_GUEST_NAME = 'removal-lineage-proof';
//! async function create({ chosen }) { await recipe({ chosen, step: 'create' }); }
//! ```

// What: The shared backend resolution and record types.
// Why: Recipe steps and hostname computation read one resolved backend record.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { GuestBackend } from '../bin/mvm-guest-backend.ts';
// ```
/// Import the backend record and the provider lookups.
/// What:
///     `GuestBackend` owns the backend kind and its `mvm` words;
///     `GuestBackendKind` is its kind tag;
///     `provider_records_folder(home, override)` resolves the folder holding virtual-provider records;
///     `recorded_provider_of(name, folder)` reads one guest's recorded provider.
/// Why:
///     `hostname_of_run_backend` reads the provider record only for a `local-beam-gcloud` backend
///     and returns the name unchanged for every other backend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type GuestBackend, GuestBackendKind, providerRecordsFolder, recordedProviderOf } from '../bin/mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackend,
    GuestBackendKind,
    provider_records_folder,
    recorded_provider_of,
};

// What: The guest facts record name and log folder.
// Why: Shared host commands take this smaller record.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { GuestFacts } from '../bin/mvm-guest-guest-facts.ts';
// ```
/// Import the guest facts record the recipe step takes.
/// What:
///     `GuestFacts` holds the guest's name and log folder.
/// Why:
///     `create`,
/// `prepare` and `destroy` hand the shared recipe helper one built from the chosen guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts } from '../bin/mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;

// What: The shared program runner and host-command recipe binding.
// Why: A step executes through one injectable supervisor seam.
//
// In TS you'd write (pseudocode):
// ```ts
// import { recipe } from '../bin/mvm-guest-host-command.ts';
// ```
/// Import the shared recipe step runner.
/// What:
///     `recipe(runner, facts, step, extraWords, backend)` runs one ZFS guest recipe step.
/// Why:
///     `create`,
/// `prepare` and `destroy` each run their recipe step through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recipe } from '../bin/mvm-guest-host-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::recipe;
/// Import the injectable program boundary every command runs through.
/// What:
///     `ProgramRunner` is the trait a runner implements to run steps and host queries.
/// Why:
///     The recipe step functions are generic in `Runner: ProgramRunner` so tests pass a recording stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '../bin/mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;

// What: The guest driver refusal class and its typed name.
// Why: Every refusal path returns the same typed error.
//
// In TS you'd write (pseudocode):
// ```ts
// import { GuestDriverError } from '../bin/mvm-guest-error.ts';
// ```
/// Import the typed refusal every step answers with.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     The recipe steps and log-folder creation answer it,
///     and `RemovalLineageStep::parse` returns `Option` so the CLI builds the refusal for an unknown word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError('mvm exec exited 1; see guest-crate-build.log');
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

// What: The owner-only folder mode from the shared guest bounds.
// Why: A driver's log folder holds guest logs and must be private.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FOLDER_MODE } from '../bin/mvm-guest-bounds.ts';
// ```
/// Import the owner-only folder mode from the shared guest bounds.
/// What:
///     `FOLDER_MODE` is the octal mode `0o700` a created log folder receives.
/// Why:
///     `make_log_folder` creates the driver's log folder with that mode so its logs stay private to the account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FOLDER_MODE } from '../bin/mvm-guest-bounds.ts';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::FOLDER_MODE;

// What: Folder creation and Unix mode support.
// Why: The log folder is created recursively with explicit owner-only permissions.
//
// In TS you'd write (pseudocode):
// ```ts
// import { mkdir } from 'node:fs/promises';
// ```
/// Import the directory builder the log folder is made with.
/// What:
///     `DirBuilder` creates a folder and its missing parents,
///     with its options set before creation;
///     the sibling `create_dir_all` takes no mode.
/// Why:
///     `make_log_folder` needs the recursive flag and the owner-only mode,
///     which only `DirBuilder` takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir } from 'node:fs/promises';
/// ```
use std::fs::DirBuilder;
/// Import the Unix extension trait that states a directory builder's permission bits.
/// What:
///     `DirBuilderExt` is the trait whose `mode` sets the permission bits on a `DirBuilder` before it creates a folder.
/// Why:
///     `make_log_folder` calls `builder.mode(FOLDER_MODE)`,
///     which does not compile unless this trait is in scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(logDir, { recursive: true, mode: 0o700 });
/// ```
use std::os::unix::fs::DirBuilderExt;
/// Import the borrowed and owned path types.
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` is an owned one.
/// Why:
///     `default_log_directory` and `hostname_of_run_backend` borrow paths,
///     while the driver's package-root value is an owned `PathBuf`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Milliseconds the guest's build of the crate and tests may take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CRATE_BUILD_TIMEOUT_MS = 5_400_000;
/// ```
pub const CRATE_BUILD_TIMEOUT_MS: i64 = 5_400_000;

/// Milliseconds the guest arm script may take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ARM_TIMEOUT_MS = 2_100_000;
/// ```
pub const ARM_TIMEOUT_MS: i64 = 2_100_000;

/// Milliseconds the host waits past the build bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILD_FINISH_MARGIN_MS = 180_000;
/// ```
pub const BUILD_FINISH_MARGIN_MS: i64 = 180_000;

/// Milliseconds the host waits past the arm bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ARM_FINISH_MARGIN_MS = 120_000;
/// ```
pub const ARM_FINISH_MARGIN_MS: i64 = 120_000;

/// The guest name used when the command line names none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_GUEST_NAME = 'removal-lineage-proof';
/// ```
pub const DEFAULT_GUEST_NAME: &str = "removal-lineage-proof";

/// The log folder name used when the command line names none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_LOG_DIRECTORY_NAME = 'removal-lineage-guest-logs';
/// ```
pub const DEFAULT_LOG_DIRECTORY_NAME: &str = "removal-lineage-guest-logs";

/// The label lines of a whole run print before their message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// label: 'git-policy removal-lineage guest'
/// ```
pub const DRIVER_LABEL: &str = "git-policy removal-lineage guest";

/// The log name of the detached crate build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// log: 'removal-lineage-build.log'
/// ```
pub const BUILD_LOG: &str = "removal-lineage-build.log";

/// The log name of the detached arm shell command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// log: 'removal-lineage-arm-shell.log'
/// ```
pub const ARM_SHELL_LOG: &str = "removal-lineage-arm-shell.log";

/// The host log name of the arm log pull.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// log: 'host-pull-arm.log'
/// ```
pub const HOST_PULL_ARM_LOG: &str = "host-pull-arm.log";

/// What step one driver command line selects,
/// or whether it names no known step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Step = 'create' | 'prepare' | 'run' | 'destroy' | 'all';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RemovalLineageStep {
    /// Create the guest through the recipe.
    Create,
    /// Prepare the guest through the recipe.
    Prepare,
    /// Push the snapshot and run both guest scripts.
    Run,
    /// Destroy the guest through the recipe.
    Destroy,
    /// Create,
    /// prepare,
    /// run and destroy in order.
    All,
}

/// What:
///     `impl RemovalLineageStep` gives the step enum its lookup `parse(word)`,
///     which maps one command word to its variant or answers `None` for any other word.
/// Why:
///     The CLI refuses a word outside the five steps before it makes the log folder,
///     with the captured `unknown step '<word>'; use create, prepare, run, destroy, all` sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// steps.get(word); // undefined for an unknown word
/// ```
impl RemovalLineageStep {
    /// Parse one step word from the command line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// steps.get(word); // unknown word is undefined
    /// ```
    pub fn parse(word: &str) -> Option<RemovalLineageStep> {
        // Match only the five steps the driver knows.
        // Why: An unknown word refuses before creating the log folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return steps.get(word);
        // ```
        return match word {
            "create" => Some(RemovalLineageStep::Create),
            "prepare" => Some(RemovalLineageStep::Prepare),
            "run" => Some(RemovalLineageStep::Run),
            "destroy" => Some(RemovalLineageStep::Destroy),
            "all" => Some(RemovalLineageStep::All),
            _ => None,
        };
    }

    /// The refusal for an unknown step word.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new GuestDriverError(`unknown step '${chosen.step}'; use create, prepare, run, destroy, all`);
    /// ```
    pub fn unknown_step_refusal(word: &str) -> GuestScriptRefusal {
        // Build the exact refusal naming the word typed and every valid step in order.
        // Why: The refusal is a GuestDriverError with the captured sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new GuestDriverError(`unknown step '${word}'; use create, prepare, run, destroy, all`);
        // ```
        return GuestScriptRefusal::guest_driver(format!(
            "unknown step '{word}'; use create, prepare, run, destroy, all"
        ));
    }
}

/// The default log folder beside the wrapper package's target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '..', 'target', DEFAULT_LOG_DIRECTORY_NAME);
/// ```
pub fn default_log_directory() -> PathBuf {
    // Resolve from this crate's manifest to the wrapper package's target folder.
    // Why: The TypeScript driver wrote its default logs there and a run from another folder agrees.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return resolve(import.meta.dirname, '..', 'target', 'removal-lineage-guest-logs');
    // ```
    let manifest: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    let Some(git_policy_folder) = manifest.parent() else {
        return manifest.join(DEFAULT_LOG_DIRECTORY_NAME);
    };
    return git_policy_folder
        .join("cli")
        .join("target")
        .join(DEFAULT_LOG_DIRECTORY_NAME);
}

/// The repository package folder holding every wrapper crate snapshot entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '..', '..', '..');
/// ```
pub fn package_root_of_this_checkout() -> PathBuf {
    // Walk from this sidecar crate to the repository's package folder.
    // Why: The snapshot copy expects the same repository-shaped root the TypeScript driver used.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const packageRoot = resolve(import.meta.dirname, '../../..');
    // ```
    let manifest: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    let ancestor: Option<&Path> = manifest.ancestors().nth(2);
    return match ancestor {
        Some(found) => found.to_path_buf(),
        None => manifest.to_path_buf(),
    };
}

/// Make the run's log folder with owner-only permissions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
/// ```
pub fn make_log_folder(path: &Path) -> Result<(), GuestScriptRefusal> {
    // Create the folder recursively with the shared private folder mode.
    // Why: Every command log and pushed script lands inside this folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(path, { recursive: true, mode: 0o700 });
    // ```
    let mut builder: DirBuilder = DirBuilder::new();
    builder.recursive(true).mode(FOLDER_MODE);
    return match builder.create(path) {
        Ok(()) => Ok(()),
        Err(error) => Err(GuestScriptRefusal::plain(error.to_string())),
    };
}

/// The hostname the named guest answers on for a resolved backend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// guestBackend().hostnameOf(name);
/// ```
pub fn hostname_of_run_backend(
    backend: &GuestBackend,
    name: &str,
    home: &Path,
    provider_records_override: Option<&str>,
) -> String {
    // Resolve the virtual provider's record only for the virtual provider backend.
    // Why: Concrete backends answer from their own rule and never read a record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (backend.kind !== 'local-beam-gcloud') return backend.hostnameOf(name);
    // const folder = providerRecordsFolder();
    // return virtualGuestHostnameOf({ name, provider: recordedProviderOf({ name, recordsDirectory: folder }) });
    // ```
    if backend.kind != GuestBackendKind::LocalBeamGcloud {
        return backend.hostname_of(name);
    }
    let folder: PathBuf = provider_records_folder(home, provider_records_override);
    let provider: String = recorded_provider_of(name, folder.as_path());
    return backend.hostname_of_with_provider(name, provider.as_str());
}

/// Create the guest through the shared ZFS recipe driver.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recipe({ chosen, step: 'create' });
/// ```
pub fn create<Runner: ProgramRunner>(
    runner: &mut Runner,
    chosen: &GuestFacts,
    backend: &GuestBackend,
) -> Result<(), GuestScriptRefusal> {
    // Hand the recipe its create step with no extra words.
    // Why: The recipe owns guest creation and the create step adds machine words itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await recipe({ chosen, step: 'create' });
    // ```
    return recipe(runner, chosen, "create", &[], backend);
}

/// Prepare the guest through the shared ZFS recipe driver.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recipe({ chosen, step: 'prepare' });
/// ```
pub fn prepare<Runner: ProgramRunner>(
    runner: &mut Runner,
    chosen: &GuestFacts,
    backend: &GuestBackend,
) -> Result<(), GuestScriptRefusal> {
    // Hand the recipe its prepare step with no extra words.
    // Why: Preparation installs OpenZFS, Rust and nextest in the created guest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await recipe({ chosen, step: 'prepare' });
    // ```
    return recipe(runner, chosen, "prepare", &[], backend);
}

/// Destroy the guest through the shared ZFS recipe driver.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recipe({ chosen, step: 'destroy' });
/// ```
pub fn destroy<Runner: ProgramRunner>(
    runner: &mut Runner,
    chosen: &GuestFacts,
    backend: &GuestBackend,
) -> Result<(), GuestScriptRefusal> {
    // Hand the recipe its destroy step with no extra words.
    // Why: The recipe removes the guest this run created.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await recipe({ chosen, step: 'destroy' });
    // ```
    return recipe(runner, chosen, "destroy", &[], backend);
}
