//! What:
//!  The removal-force guest driver's constants,
//!  default paths,
//!  typed options and backend-followed-by-arm resolution.
//! Why:
//!  The driver's timeouts,
//!  default guest name and log folder,
//!  and validation order must match `removal-force-guest.ts` while the Rust
//!  port parses its documented flags with `clap`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { options, defaultLogDirectory } from './removal-force-guest.ts';
//! ```

/// Import the parsed command record.
/// What:
///     `RemovalForceCommand` owns the clap fields before defaults and
///     validation (siblings `RemovalForceOptions` are the resolved record).
/// Why:
///     Resolution reads the step and flags from one typed command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const read = runArguments({ argv: process.argv.slice(2) });
/// ```
use crate::check_guest_removal_force_command::RemovalForceCommand;

/// Import the arm catalog selection helper.
/// What:
///     `selected_arms` validates the comma-separated `--arms` word and
///     returns catalog-ordered arm references (siblings `filterset_of` and `markers_of` format the selected arms).
/// Why:
///     Options resolution runs this validation before step dispatch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { selectedArms } from './removal-force-guest-arms.ts';
/// ```
use crate::check_guest_removal_force_arms::{
    RemovalForceArm,
    selected_arms,
};

/// Import the resolved backend and its resolution refusal.
/// What:
///     `GuestBackend` is the full backend record and `resolve_guest_backend` returns the TypeScript-classed refusal
///     (sibling `GuestScriptRefusal` is this driver's error record).
/// Why:
///     Backend resolution happens first and converts its refusal exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveGuestBackend } from '../bin/mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
/// Import the shared backend resolver.
/// What:
///     `resolve_guest_backend(rawWord, envWord)` answers a `GuestBackend` from the explicit word or `MVM_BACKEND`
///     and refuses a missing or unknown word with the shared `GuestBackendChoiceError`.
/// Why:
///     `resolve_removal_force_options` resolves the backend first and wraps that refusal as a plain error,
///     the way the TypeScript resolver threw it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveGuestBackend } from '../bin/mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend_resolution::resolve_guest_backend;

/// Import the shared refusal record.
/// What:
///     `GuestScriptRefusal` carries the TypeScript error name and sentence.
/// Why:
///     Validation failures return that typed refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(message);
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// Import the guest facts records.
/// What:
///     `GuestChosen` holds the guest name and log folder for script helpers,
///     and `GuestFacts` holds the same pair for recipe and snapshot helpers
///     (siblings `RemovalForceOptions` add this driver's flags).
/// Why:
///     Options resolve into both existing host-side records.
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
///     `RemovalForceOptions::chosen` builds one from the options for the script helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestChosen = { readonly name: string; readonly logDir: string };
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;

/// Import the Node-compatible path join helper.
/// What:
///     `join_posix` joins and normalizes POSIX path parts the way `node:path`
///     does (sibling `std::path` keeps `..` and replaces on absolute parts).
/// Why:
///     The default log folder and package root match the TypeScript `resolve` answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// ```
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;

/// Import `PathBuf` for the package root path value.
/// What:
///     `PathBuf` is an owned filesystem path (siblings `Path` borrows and `String` loses path handling).
/// Why:
///     The snapshot push takes an owned package root from the binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// ```
use std::path::PathBuf;

/// What:
///  Milliseconds the guest's build of the library and its test binary may take;
///  `i64` matches the shared guest time bounds (siblings `u64` and `i32` are narrower or unsigned).
/// Why:
///  The bound stops a hung build rather than expecting the host to beat a deadline;
///  the TypeScript driver uses this measured value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CRATE_BUILD_TIMEOUT_MS = 2_400_000;
/// ```
pub const CRATE_BUILD_TIMEOUT_MS: i64 = 2_400_000;

/// What:
///  Milliseconds the guest's selected arms may take;
///  `i64` matches the shared millisecond arithmetic.
/// Why:
///  This bound stops a hung arm run after the catalog's scenes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ARM_TIMEOUT_MS = 1_800_000;
/// ```
pub const ARM_TIMEOUT_MS: i64 = 1_800_000;

/// What:
///  Milliseconds the host waits past the build's bound so the guest can write its final status line;
///  `i64` adds to the build bound without narrowing.
/// Why:
///  The completion wait ends only after the guest has a chance to report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILD_FINISH_MARGIN_MS = 180_000;
/// ```
pub const BUILD_FINISH_MARGIN_MS: i64 = 180_000;

/// What:
///  Milliseconds the host waits past the arms' bound so the guest can write its final status line;
///  `i64` adds to the arm bound without narrowing.
/// Why:
///  The arm-shell completion wait carries this extra margin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ARM_FINISH_MARGIN_MS = 120_000;
/// ```
pub const ARM_FINISH_MARGIN_MS: i64 = 120_000;

/// What:
///  The guest name a run takes when `--name` names none;
///  `&'static str` is baked into the binary (sibling `String` would allocate
///  for one constant).
/// Why:
///  Every command and script names this default guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_GUEST_NAME = 'removal-force-guest';
/// ```
pub const DEFAULT_GUEST_NAME: &str = "removal-force-guest";

/// What:
///  The host log folder name under `package/git-policy/cli/target` when `--log-dir` names none.
/// Why:
///  The default log path sits beside the old TypeScript driver's logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_LOG_DIRECTORY_NAME = 'removal-force-guest-logs';
/// ```
pub const DEFAULT_LOG_DIRECTORY_NAME: &str = "removal-force-guest-logs";

/// What:
///  The guest log where the arm script's own output is kept.
/// Why:
///  The start and completion steps name this log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ARM_SHELL_LOG = 'removal-force-arm-shell.log';
/// ```
pub const ARM_SHELL_LOG: &str = "removal-force-arm-shell.log";

/// What:
///  The guest log where the crate build's output is kept.
/// Why:
///  The build step's start and completion steps name this log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILD_LOG = 'removal-force-build.log';
/// ```
pub const BUILD_LOG: &str = "removal-force-build.log";

/// What:
///  The label a whole run prints in its kept-guest and destruction lines.
/// Why:
///  The shared whole-run reporter receives this driver's fixed label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// label: 'git-policy removal-force guest'
/// ```
pub const RUN_LABEL: &str = "git-policy removal-force guest";

/// What:
///  The TypeScript driver's resolved options:
///  the step,
///  guest name,
///  log folder,
///  keep and fresh decisions,
///  and selected arms in catalog order.
///  Owned strings survive the argv scan and arms borrow the static catalog
///  (siblings `&str` fields would borrow temporary parsed words).
/// Why:
///  Every step reads this one record instead of rescanning the command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Options = GuestDriverOptions & { readonly fresh: boolean; readonly arms: readonly RemovalForceArm[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RemovalForceOptions {
    /// What:
    ///  The step the run performs,
    ///  empty when the command named none.
    /// Why:
    ///  Dispatch refuses an unknown or empty step before making the log folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly step: string;
    /// ```
    pub step: String,
    /// What:
    ///  The guest this run drives.
    /// Why:
    ///  Every guest command and script names it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly name: string;
    /// ```
    pub name: String,
    /// What:
    ///  The host folder every log lands in.
    /// Why:
    ///  The driver creates it and every host command writes inside it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly logDir: string;
    /// ```
    pub log_dir: String,
    /// What:
    ///  Whether a whole run keeps its guest for inspection.
    /// Why:
    ///  The shared whole-run lifecycle reads this decision.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly keepGuest: boolean;
    /// ```
    pub keep_guest: bool,
    /// What:
    ///  Whether the build script throws the guest's crate folder away first.
    /// Why:
    ///  The build step passes this to `build_script`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly fresh: boolean;
    /// ```
    pub fresh: bool,
    /// What:
    ///  The selected arms in the catalog's order,
    ///  as references into the static catalog.
    /// Why:
    ///  The arm step builds its filterset and markers from them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly arms: readonly RemovalForceArm[];
    /// ```
    pub arms: Vec<&'static RemovalForceArm>,
}

/// What:
///  The resolved options and the backend every step drives.
///  `GuestBackend` owns its words while the options own the parsed words
///  (sibling tuple would hide the two named parts).
/// Why:
///  Resolution returns both after backend validation and arm selection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const backend = guestBackend();
/// const runOptions = options();
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedRemovalForceOptions {
    /// What:
    ///  The resolved driver options.
    /// Why:
    ///  Step dispatch and every helper read this record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const runOptions = options();
    /// ```
    pub options: RemovalForceOptions,
    /// What:
    ///  The backend record every `mvm` and recipe command names.
    /// Why:
    ///  The driver carries one backend through all steps.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const backend = guestBackend();
    /// ```
    pub backend: GuestBackend,
}

/// What:
///     `impl RemovalForceOptions` gives the options record its two guest-record conversions:
///     `chosen` answers the pair the shared script helpers take,
///     and `facts` the same pair as the recipe and snapshot helper's `GuestFacts`.
/// Why:
///     The driver's steps need the guest name and log folder in those two types,
///     and both are built from the one parsed record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = { name: options.name, logDir: options.logDir };
/// const facts = { name: options.name, logDir: options.logDir };
/// ```
impl RemovalForceOptions {
    /// The chosen guest record for the shared script helpers.
    pub fn chosen(&self) -> GuestChosen {
        return GuestChosen {
            name: self.name.clone(),
            log_dir: self.log_dir.clone(),
        };
    }

    /// The guest facts record for the shared recipe and snapshot helpers.
    pub fn facts(&self) -> GuestFacts {
        return GuestFacts {
            name: self.name.clone(),
            log_dir: self.log_dir.clone(),
        };
    }
}

/// What:
///  The default log folder the TypeScript driver derives from its own source folder,
///  which is this package's sibling `cli/target/removal-force-guest-logs`.
///  The returned `String` owns the normalized path.
/// Why:
///  A run with no `--log-dir` writes beside the old driver's default folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function defaultLogDirectory(): string {
///   return resolve(import.meta.dirname, '..', 'target', DEFAULT_LOG_DIRECTORY_NAME);
/// }
/// ```
pub fn default_log_directory() -> String {
    // What: Read this crate's manifest folder from the build.
    // Why: The default path must not depend on the process directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const here = import.meta.dirname;
    // ```
    let manifest_dir: String = String::from(env!("CARGO_MANIFEST_DIR"));
    // What: Join the sibling CLI package's target folder.
    // Why: `cli.e2e` sits beside `cli`, whose target holds the old default logs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return resolve(manifestDir, '../cli/target/removal-force-guest-logs');
    // ```
    return join_posix(&[
        manifest_dir,
        String::from(".."),
        String::from("cli"),
        String::from("target"),
        String::from(DEFAULT_LOG_DIRECTORY_NAME),
    ]);
}

/// What:
///  The repository's `package` root above this crate's manifest folder.
///  `PathBuf` owns the joined path for the snapshot copy.
/// Why:
///  The wrapper snapshot copies crates below `package`,
///  and the binary must find them without depending on the process directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const packageRoot = resolve(import.meta.dirname, '../../..');
/// ```
pub fn package_root_above_crate() -> PathBuf {
    // What: This crate lives at `<repo>/package/git-policy/cli.e2e`.
    // Why: Two parent steps reach `<repo>/package`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return resolve(import.meta.dirname, '../..');
    // ```
    let manifest_dir: String = String::from(env!("CARGO_MANIFEST_DIR"));
    let joined: String = join_posix(&[manifest_dir, String::from(".."), String::from("..")]);
    return PathBuf::from(joined);
}

/// What:
///  Resolve the parsed command into the driver's options and backend.
///  `command` is borrowed because resolution only reads it,
///  defaults are borrowed `&str`,
///  and the result owns the options and backend.
/// Why:
///  Backend validation runs first,
///  then arm validation,
///  matching the TypeScript driver's order before step dispatch or folder creation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveOptions(command, defaultName, defaultLogDir, env): Resolved {
///   const backend = guestBackend(); // throws no/unknown backend first
///   const options = options();      // validates --arms
///   return { options, backend };
/// }
/// ```
pub fn resolve_removal_force_options(
    command: &RemovalForceCommand,
    default_name: &str,
    default_log_dir: &str,
    env_word: Option<&str>,
) -> Result<ResolvedRemovalForceOptions, GuestScriptRefusal> {
    // What: Resolve the backend from `--backend` or `MVM_BACKEND`.
    // Why: A missing or unknown backend refuses before arm validation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const backend = resolveGuestBackend({ raw: command.backend, env });
    // ```
    let backend: GuestBackend = match resolve_guest_backend(command.backend.as_deref(), env_word) {
        Ok(found) => found,
        Err(refusal) => {
            // What: Wrap the backend sentence in a plain Error refusal.
            // Why: The TypeScript backend resolver throws a plain `Error`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(refusal.message);
            // ```
            return Err(GuestScriptRefusal::plain(refusal.message().to_owned()));
        }
    };
    // What: Select the arms named by `--arms`, or the whole catalog when absent.
    // Why: An unknown arm refuses before step dispatch and folder creation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arms = selectedArms({ word: command.arms ?? '' });
    // ```
    let arms: Vec<&'static RemovalForceArm> = selected_arms(command.arms.as_deref().unwrap_or(""))?;
    // What: Apply the default guest name when `--name` is absent.
    // Why: The default belongs to this driver.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = flagWord({ read, flag: '--name', fallback: defaultName });
    // ```
    let name: String = match command.name.as_ref() {
        Some(parsed) => parsed.clone(),
        None => default_name.to_owned(),
    };
    // What: Apply the default log folder when `--log-dir` is absent.
    // Why: The default belongs to this driver.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const logDir = flagWord({ read, flag: '--log-dir', fallback: defaultLogDir });
    // ```
    let log_dir: String = match command.log_dir.as_ref() {
        Some(parsed) => parsed.clone(),
        None => default_log_dir.to_owned(),
    };
    // What: Keep the step word or empty text when absent.
    // Why: An absent step earns the captured `unknown step ''` refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const step = command.step ?? '';
    // ```
    let step: String = command.step.clone().unwrap_or_default();
    // What: Return the options and backend together.
    // Why: Every later step reads one resolved pair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { options: { step, name, logDir, keepGuest, fresh, arms }, backend };
    // ```
    return Ok(ResolvedRemovalForceOptions {
        options: RemovalForceOptions {
            step,
            name,
            log_dir,
            keep_guest: command.keep_guest,
            fresh: command.fresh,
            arms,
        },
        backend,
    });
}
