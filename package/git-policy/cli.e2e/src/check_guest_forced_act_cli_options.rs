//! Command-line options of the forced-act guest driver.
//!
//! What:
//!  Parses the step word and the shared flags with `clap`,
//!  keeps the first occurrence of each repeated flag as the legacy scan did,
//!  and adds the driver's `--image` and `--kernel-release` flags.
//! Why:
//!  The driver keeps its existing step and shared flags,
//!  its `--name` and `--log-dir` defaults and its extra recipe flags while clap rejects a
//!  mistyped flag or missing value before any guest step.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const chosen = guestDriverOptions({ argv, defaultName: 'forced-act', defaultLogDir });
//! const image = flagWord({ read, flag: '--image', fallback: '' });
//! ```

/// Import the forced-act driver's default guest name.
/// What:
///     `DEFAULT_NAME` is the guest name this driver uses when `--name` names none.
/// Why:
///     `default_name` exposes it to callers that build driver options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { defaultName } from './check-guest-forced-act-constants.ts';
/// ```
use crate::check_guest_forced_act_constants::DEFAULT_NAME;
/// Import this driver's error type.
/// What:
///     `CheckGuestForcedActError` is the driver's failure value,
///     carrying the original error class name and the refusal sentence.
/// Why:
///     `unknown_step_error` and `make_log_folder` answer it,
///     so a refused step word or log folder carries the class and words the ported tests assert.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error("unknown step 'no-such-step'; use create, prepare, build, user-manager, stops-report, run, arm, release, destroy or all");
/// ```
use crate::check_guest_forced_act_error::CheckGuestForcedActError;
/// Import clap's action selector for repeated flags.
/// What:
///     `ArgAction::Append` tells clap to collect every occurrence of a flag into a list instead of replacing or
///     rejecting the next one (its sibling `set` keeps only one).
/// Why:
///     The driver must keep each repeated flag's occurrences in order,
///     because the legacy scan takes the first one;
///     appending makes `first_word` able to choose it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // collect every --name value, then take the first
/// ```
use clap::ArgAction;
/// Import the command-line parser trait.
/// What:
///     `Parser`,
/// written above a type as `#[derive(Parser)]`,
///     makes the command-line grammar out of the type's fields and gives `try_parse_from` its checks and errors;
///     `clap` is the most used Rust command-line library,
///     and the sibling approach of building options from function calls is for programs that learn them while running.
/// Why:
///     `ForcedActFlags` derives the parser for its six flags and `parse_forced_act_command` parses through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::Parser;
/// Import the shared driver options record.
/// What:
///     `GuestDriverOptions` holds the resolved step,
///     guest name,
///     log folder and `--keep-guest` flag.
/// Why:
///     `ForcedActOptions` wraps one as its `driver` field and dereferences to it,
///     so the shared steps read their options from the same record type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestDriverOptions = { step: string; name: string; logDir: string; keepGuest: boolean };
/// ```
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
/// Import the dereference trait the options record implements.
/// What:
///     `Deref` is the standard library trait that lets a value be read through `*` or used where its target type is
///     expected;
///     its sibling `DerefMut` also allows writing through it.
/// Why:
///     `ForcedActOptions` implements it so a caller or shared step reads the shared `GuestDriverOptions` without naming the
///     field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ForcedActOptions extends GuestDriverOptions {}
/// ```
use std::ops::Deref;
/// Import the path component type the default log path is normalised through.
/// What:
///     `Component` is one piece of a path:
/// a root,
///     a normal name,
///     a `.`,
/// a `..` or a Windows prefix (its sibling iteration only yields the whole path).
/// Why:
///     `default_log_dir` walks the components of the manifest-based path to collapse its `..` segment the way the
///     TypeScript `resolve` did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// resolve(import.meta.dirname, '../cli/target/forced-act-guest-logs');
/// ```
use std::path::Component;
/// Import the borrowed path type.
/// What:
///     `Path` is a borrowed filesystem path,
///     whose owned sibling is `PathBuf`;
///     `default_log_dir` starts from the manifest folder as a borrowed path.
/// Why:
///     The manifest folder is a fixed compile-time path,
///     so no owned value is needed to start building the default log folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const manifest = import.meta.dirname;
/// ```
use std::path::Path;
/// Import the owned path type.
/// What:
///     `PathBuf` is a heap-allocated owned filesystem path,
///     whose sibling `&Path` is a borrowed path the standard library functions take.
/// Why:
///     `default_log_dir` joins and normalises the default log path as an owned value before converting it to text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const joined: string = resolve(manifest, '../cli/target/forced-act-guest-logs');
/// ```
use std::path::PathBuf;

/// What:
///  The parsed flag words after the step,
///  with repeated flags kept in order.
/// Why:
///  The legacy driver reads the first occurrence of each flag,
///  so an appended list lets the conversion choose it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const read = runArguments({ argv });
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Parser)]
#[command(
    name = "forced-act-guest",
    about = "Drives the forced act's guest arm.",
    long_about = None,
    disable_help_flag = true,
    disable_version_flag = true
)]
pub struct ForcedActFlags {
    /// The guest name from `--name`,
    /// first occurrence winning.
    #[arg(long = "name", value_name = "GUEST", action = ArgAction::Append)]
    pub name: Vec<String>,
    /// The log folder from `--log-dir`,
    /// first occurrence winning.
    #[arg(long = "log-dir", value_name = "FOLDER", action = ArgAction::Append)]
    pub log_dir: Vec<String>,
    /// Whether `--keep-guest` was given.
    #[arg(long = "keep-guest")]
    pub keep_guest: bool,
    /// The backend word from `--backend`,
    /// first occurrence winning.
    #[arg(long = "backend", value_name = "BACKEND", action = ArgAction::Append)]
    pub backend: Vec<String>,
    /// The recipe template from `--image`,
    /// first occurrence winning.
    #[arg(long = "image", value_name = "IMAGE", action = ArgAction::Append)]
    pub image: Vec<String>,
    /// The kernel release from `--kernel-release`,
    /// first occurrence winning.
    #[arg(long = "kernel-release", value_name = "RELEASE", action = ArgAction::Append)]
    pub kernel_release: Vec<String>,
    /// Any non-flag word after the step,
    /// which the legacy scan ignores.
    #[arg(value_name = "REST", num_args = 0.., hide = true)]
    pub rest: Vec<String>,
}

/// What:
///  One parsed driver command:
///  the step word and the parsed flags.
/// Why:
///  The legacy driver takes the first word as its step even when it begins with a hyphen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const step = argv[0] ?? '';
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ForcedActCommand {
    /// The first command-line word,
    /// or empty text when none was given.
    pub step: String,
    /// The flags parsed from the words after the step.
    pub flags: ForcedActFlags,
}

/// What:
///  The driver's parsed options and its extra recipe flags.
/// Why:
///  The shared steps take `GuestDriverOptions`,
///  while the recipe steps also need `--image` and `--kernel-release`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ForcedActOptions = GuestDriverOptions & { image: string; kernel_release: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ForcedActOptions {
    /// The shared step,
    /// guest name,
    /// log folder and keep flag.
    driver: GuestDriverOptions,
    /// The recipe template,
    /// empty when none was named.
    pub image: String,
    /// The recipe kernel release,
    /// empty when none was named.
    pub kernel_release: String,
}

/// What:
///     `impl Deref for ForcedActOptions` makes the options record read as its inner `GuestDriverOptions`,
///     so the shared driver fields are reached through the record itself.
/// Why:
///     The shared steps expect one `GuestDriverOptions`,
///     and the forced-act record adds only the two recipe image words beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ForcedActOptions extends GuestDriverOptions {}
/// ```
impl Deref for ForcedActOptions {
    /// What:
    ///     `type Target = GuestDriverOptions` names the type `*options` and `forwards` through `deref` produce.
    /// Why:
    ///     It is the shared driver options record this record wraps,
    ///     so the shared fields resolve to the same types.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const driver: GuestDriverOptions;
    /// ```
    type Target = GuestDriverOptions;

    /// Read the shared driver options through this record.
    fn deref(&self) -> &GuestDriverOptions {
        return &self.driver;
    }
}

/// Parse the command line words after the program name.
///
/// The first word is the step;
/// clap parses only the words after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [step = '', ...afterStep] = argv;
/// ```
pub fn parse_forced_act_command(
    argv: &[String],
) -> Result<ForcedActCommand, clap::Error> {
    let step: String = match argv.first() {
        Some(first) => first.clone(),
        None => String::new(),
    };
    let mut words: Vec<String> = Vec::with_capacity(argv.len());
    words.push(String::from("forced-act-guest"));
    words.extend(argv.iter().skip(1).cloned());
    let flags: ForcedActFlags = ForcedActFlags::try_parse_from(words)?;
    return Ok(ForcedActCommand {
        step,
        flags,
    });
}

/// Read the first word of one appended flag list,
/// or empty text.
fn first_word(words: &[String]) -> String {
    return match words.first() {
        Some(word) => word.clone(),
        None => String::new(),
    };
}

/// Convert one parsed command into the driver options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// guestDriverOptions({ argv, defaultName, defaultLogDir });
/// ```
pub fn forced_act_options(
    command: &ForcedActCommand,
    default_name: &str,
    default_log_dir: &str,
) -> ForcedActOptions {
    let name: String = match command.flags.name.first() {
        Some(word) => word.clone(),
        None => default_name.to_owned(),
    };
    let log_dir: String = match command.flags.log_dir.first() {
        Some(word) => word.clone(),
        None => default_log_dir.to_owned(),
    };
    let driver: GuestDriverOptions = GuestDriverOptions {
        step: command.step.clone(),
        name,
        log_dir,
        keep_guest: command.flags.keep_guest,
    };
    return ForcedActOptions {
        driver,
        image: first_word(command.flags.image.as_slice()),
        kernel_release: first_word(command.flags.kernel_release.as_slice()),
    };
}

/// Resolve the default log folder beside the wrapper's target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '..', 'target', 'forced-act-guest-logs');
/// ```
pub fn default_log_dir() -> String {
    // The sidecar manifest folder is package/git-policy/cli.e2e, so ../cli is
    // the wrapper package whose target folder holds the logs.
    let joined: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cli/target/forced-act-guest-logs");
    let mut normalized: PathBuf = PathBuf::new();
    for component in joined.components() {
        match component {
            Component::ParentDir => {
                normalized.pop();
            }
            Component::CurDir => {}
            other => {
                normalized.push(other.as_os_str());
            }
        }
    }
    return normalized.to_string_lossy().into_owned();
}

/// Report whether one step name is one of the driver's ten steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// step !== undefined;
/// ```
pub fn is_known_step(step: &str) -> bool {
    return matches!(
        step,
        "create"
            | "prepare"
            | "build"
            | "user-manager"
            | "stops-report"
            | "run"
            | "arm"
            | "release"
            | "destroy"
            | "all"
    );
}

/// The one refusal an unknown step sentence prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Error(`unknown step '${chosen.step}'; use create, prepare, build, user-manager, stops-report, run, arm, release, destroy or all`);
/// ```
pub fn unknown_step_error(step: &str) -> CheckGuestForcedActError {
    return CheckGuestForcedActError::plain(format!(
        "unknown step '{step}'; use create, prepare, build, user-manager, stops-report, run, arm, release, destroy or all"
    ));
}

/// Create one owner-only log folder recursively.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(chosen.logDir, { recursive: true, mode: 0o700 });
/// ```
pub fn make_log_folder(log_dir: &str) -> Result<(), CheckGuestForcedActError> {
    /// Import the Unix extension trait that states a directory builder's permission bits.
    /// What:
    ///     `DirBuilderExt` is the trait whose `mode` sets the permission bits on a `DirBuilder` before it creates a folder.
    /// Why:
    ///     This local import lets `make_log_folder` call `builder.mode(0o700)`,
    ///     which does not compile unless the trait is in scope.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await mkdir(logDir, { recursive: true, mode: 0o700 });
    /// ```
    use std::os::unix::fs::DirBuilderExt;
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true).mode(0o700);
    return match builder.create(log_dir) {
        Ok(()) => Ok(()),
        Err(error) => Err(CheckGuestForcedActError::plain(error.to_string())),
    };
}

/// The default guest name,
/// exposed for callers building driver options.
pub fn default_name() -> &'static str {
    return DEFAULT_NAME;
}
