//! What:
//!  The command line,
//!  defaults and step words of the settling-command guest driver,
//!  and the recipe's extra option words.
//! Why:
//!  The TypeScript driver parses one step word,
//!  four shared driver flags and two recipe options;
//!  the Rust CLI keeps them through clap and the existing guest option models.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const runOptions = options();
//! const step = steps.get(runOptions.step);
//! ```

/// Import `clap::Parser` for the derive-based command line grammar.
/// What:
///     `Parser` turns the field attributes into `try_parse_from` and a typed record.
/// Why:
///     The runnable CLI and tests both need clap's typed parsing without exiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseArgs({ args: process.argv.slice(2) });
/// ```
use clap::Parser;

/// Import the shared guest command record and its options conversion.
/// What:
///     `GuestDriverCommand` and `guest_driver_options_from_command` own the
///     four shared guest flags and their defaults.
/// Why:
///     The new driver reuses the shared option conversion and defaults.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestDriverOptions } from './mvm-guest-options.ts';
/// ```
use git_policy_cli_container_tests::guest_options_clap::{
    GuestDriverCommand,
    guest_driver_options_from_command,
};

/// Import the shared driver options and refusal models.
/// What:
///     `GuestDriverOptions` owns the parsed step,
/// guest name,
/// log folder and keep flag;
/// `GuestScriptRefusal` carries the unknown-step refusal.
/// Why:
///     The driver options and refusal are the existing typed boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestDriverOptions } from './mvm-guest-options.ts';
/// import { GuestDriverError } from './mvm-guest-error.ts';
/// ```
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
/// Import the typed refusal an unknown step word earns.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads;
///     `plain` builds a plain `Error`.
/// Why:
///     The unknown-step refusal is returned as one of these and printed with its class name and sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error("unknown step 'no-such-step'; give create, prepare, run, destroy or all");
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// Import `Path` and `PathBuf` for the default log folder below the package root.
/// What:
///     `Path` borrows the package root and `PathBuf` owns the constructed folder.
/// Why:
///     The default folder follows the checked-out package,
/// never the current directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '..', 'target', 'settling-command-guest-logs');
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The guest name a command line that names none takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_GUEST_NAME = 'settling-command-arm';
/// ```
pub const DEFAULT_GUEST_NAME: &str = "settling-command-arm";

/// The log folder name inside the Git-policy package's build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_LOG_DIRECTORY_NAME = 'settling-command-guest-logs';
/// ```
pub const DEFAULT_LOG_DIRECTORY_NAME: &str = "settling-command-guest-logs";

/// What:
///  The five steps this driver knows.
///  The enum is the typed branch record for dispatch and names them in the unknown-step refusal.
/// Why:
///  A plain string could drift from the five-step table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Step = 'create' | 'prepare' | 'run' | 'destroy' | 'all';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CheckGuestSettlingStep {
    /// Run one recipe create step.
    Create,
    /// Run one recipe prepare step.
    Prepare,
    /// Push the snapshot,
    /// build the crate,
    /// run the arm and judge its log.
    Run,
    /// Run one recipe destroy step.
    Destroy,
    /// Create,
    /// prepare,
    /// run and destroy in order.
    All,
}

/// What:
///     `impl CheckGuestSettlingStep` gives the step enum its constant list `NAMES` (the five step words in refusal
///     order) and its `parse` lookup,
///     which maps a command word to its variant or answers `None` for any other word.
/// Why:
///     The CLI refuses a word outside those five steps before it makes the log folder,
///     naming the known words from the same list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...steps.keys()].join(', ');
/// ```
impl CheckGuestSettlingStep {
    /// The step words in refusal order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// [...steps.keys()].join(', ');
    /// ```
    pub const NAMES: &'static str = "create, prepare, run, destroy, all";

    /// Read one step word.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const step = steps.get(runOptions.step);
    /// ```
    pub fn parse(word: &str) -> Option<CheckGuestSettlingStep> {
        // Match each known command-line word to its typed step.
        // Why: Dispatch and the refusal share one closed step list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (word) { case 'create': return Create; ... default: return undefined; }
        // ```
        return match word {
            "create" => Some(CheckGuestSettlingStep::Create),
            "prepare" => Some(CheckGuestSettlingStep::Prepare),
            "run" => Some(CheckGuestSettlingStep::Run),
            "destroy" => Some(CheckGuestSettlingStep::Destroy),
            "all" => Some(CheckGuestSettlingStep::All),
            _ => None,
        };
    }

    /// The recipe word this step names,
    /// absent for the run-only steps.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// step === 'create' ? 'create' : step === 'prepare' ? 'prepare' : step === 'destroy' ? 'destroy' : undefined;
    /// ```
    pub fn recipe_word(self) -> Option<&'static str> {
        // Map the three recipe steps to the word the ZFS recipe reads.
        // Why: Run and all dispatch through their own step loops.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (self === Create) return 'create'; ...
        // ```
        return match self {
            CheckGuestSettlingStep::Create => Some("create"),
            CheckGuestSettlingStep::Prepare => Some("prepare"),
            CheckGuestSettlingStep::Destroy => Some("destroy"),
            CheckGuestSettlingStep::Run | CheckGuestSettlingStep::All => None,
        };
    }
}

/// What:
///  One parsed settling-command driver command line.
///  The shared flags are repeated here with `--backend` kept as raw text so
///  backend resolution reports the same unknown-backend sentence as the TypeScript driver.
/// Why:
///  `--image` and `--kernel-release` are this driver's own options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Options = GuestDriverOptions & { image?: string; kernelRelease?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Parser)]
#[command(
    name = "check_guest_settling",
    about = "Drives the settling command's guest arm.",
    long_about = None,
    disable_help_flag = true,
    disable_version_flag = true
)]
pub struct CheckGuestSettlingCommand {
    /// The step word.
    #[arg(value_name = "STEP", allow_hyphen_values = true)]
    pub step: Option<String>,
    /// The guest name from `--name`.
    #[arg(long = "name", value_name = "GUEST")]
    pub name: Option<String>,
    /// The log folder from `--log-dir`.
    #[arg(long = "log-dir", value_name = "FOLDER")]
    pub log_dir: Option<String>,
    /// Whether `--keep-guest` was given.
    #[arg(long = "keep-guest")]
    pub keep_guest: bool,
    /// The raw backend word from `--backend`.
    #[arg(long = "backend", value_name = "BACKEND")]
    pub backend: Option<String>,
    /// The custom template image for the recipe steps.
    #[arg(long = "image", value_name = "IMAGE")]
    pub image: Option<String>,
    /// The kernel release that custom template boots.
    #[arg(long = "kernel-release", value_name = "RELEASE")]
    pub kernel_release: Option<String>,
}

/// What:
///  The parsed driver options plus the two recipe option values.
///  Empty image or kernel values are absent,
///  as the TypeScript option reader omits them.
/// Why:
///  The recipe extra words and the run share one typed options record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ...guestDriverOptions(...), image?: string, kernelRelease?: string }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckGuestSettlingOptions {
    /// The four shared driver options.
    pub driver: GuestDriverOptions,
    /// The non-empty custom template image.
    pub image: Option<String>,
    /// The non-empty kernel release.
    pub kernel_release: Option<String>,
}

/// The default log folder below a repository's `package` folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '..', 'target', 'settling-command-guest-logs');
/// ```
pub fn default_log_directory(package_root: &Path) -> PathBuf {
    // Append the package path of the TypeScript driver's default log folder.
    // Why: The default follows the package folder, never the current directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return resolve(packageRoot, 'git-policy', 'cli', 'target', DEFAULT_LOG_DIRECTORY_NAME);
    // ```
    return package_root
        .join("git-policy")
        .join("cli")
        .join("target")
        .join(DEFAULT_LOG_DIRECTORY_NAME);
}

/// Parse the words after the program name into the typed command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseArgs({ args: process.argv.slice(2) });
/// ```
pub fn parse_check_guest_settling_command(
    argv: &[String],
) -> Result<CheckGuestSettlingCommand, clap::Error> {
    // Prepend the program name clap expects at index zero.
    // Why: Tests and callers pass only the argument words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return CheckGuestSettlingCommand.tryParseFrom(['check_guest_settling', ...argv]);
    // ```
    let mut words: Vec<String> = Vec::with_capacity(argv.len().saturating_add(1));
    words.push(String::from("check_guest_settling"));
    words.extend(argv.iter().cloned());
    return CheckGuestSettlingCommand::try_parse_from(words);
}

/// Turn a parsed command into shared driver options and this driver's two recipe values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const driver = guestDriverOptions({ argv, defaultName, defaultLogDir });
/// return { ...driver, ...(image === '' ? {} : { image }), ...(kernelRelease === '' ? {} : { kernelRelease }) };
/// ```
pub fn check_guest_settling_options(
    command: &CheckGuestSettlingCommand,
    default_log_dir: &Path,
) -> CheckGuestSettlingOptions {
    // Build the shared clap record for the existing defaults conversion.
    // Why: `--backend` stays raw here and is resolved separately.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shared = { ...command, backend: undefined };
    // ```
    let shared: GuestDriverCommand = GuestDriverCommand {
        step: command.step.clone(),
        name: command.name.clone(),
        log_dir: command.log_dir.clone(),
        keep_guest: command.keep_guest,
        backend: None,
    };
    // Convert the shared flags with the driver's default log folder text.
    // Why: The defaults and empty-value rules match the shared guest options.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const driver = guestDriverOptions({ argv, defaultName: DEFAULT_GUEST_NAME, defaultLogDir: defaultLogDir.toString() });
    // ```
    let log_dir_text: String = default_log_dir.to_string_lossy().into_owned();
    let driver: GuestDriverOptions = guest_driver_options_from_command(
        &shared,
        DEFAULT_GUEST_NAME,
        log_dir_text.as_str(),
    );
    return CheckGuestSettlingOptions {
        driver,
        image: non_empty_word(command.image.as_deref()),
        kernel_release: non_empty_word(command.kernel_release.as_deref()),
    };
}

/// Keep a non-empty option word and drop an empty one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// image === '' ? undefined : image;
/// ```
fn non_empty_word(value: Option<&str>) -> Option<String> {
    // Treat an absent or empty option value as absent.
    // Why: The TypeScript option reader omits empty image and kernel values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value === undefined || value === '' ? undefined : value;
    // ```
    return match value {
        Some(text) if !text.is_empty() => Some(text.to_owned()),
        _ => None,
    };
}

/// Read one step word or return the driver's unknown-step refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (step === undefined) throw new GuestDriverError(`unknown step '${runOptions.step}'; use ${[...steps.keys()].join(', ')}`);
/// ```
pub fn check_guest_settling_step(
    word: &str,
) -> Result<CheckGuestSettlingStep, GuestScriptRefusal> {
    // Dispatch through the closed step table or refuse with the exact sentence.
    // Why: Unknown steps are refused before the log folder is made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const step = steps.get(word);
    // if (step === undefined) throw new GuestDriverError(...);
    // ```
    return match CheckGuestSettlingStep::parse(word) {
        Some(step) => Ok(step),
        None => Err(GuestScriptRefusal::guest_driver(format!(
            "unknown step '{word}'; use {}",
            CheckGuestSettlingStep::NAMES
        ))),
    };
}

/// The extra recipe words for one run's `--image` and `--kernel-release`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = [];
/// if (chosen.image !== undefined) words.push('--image', chosen.image);
/// if (chosen.kernelRelease !== undefined) words.push('--kernel-release', chosen.kernelRelease);
/// return words;
/// ```
pub fn recipe_extra_arguments(options: &CheckGuestSettlingOptions) -> Vec<String> {
    // Append each present option in the recipe's own option order.
    // Why: The recipe reads these two options after the shared guest words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = [];
    // if (options.image !== undefined) words.push('--image', options.image);
    // if (options.kernelRelease !== undefined) words.push('--kernel-release', options.kernelRelease);
    // return words;
    // ```
    let mut words: Vec<String> = Vec::new();
    if let Some(image) = options.image.as_deref() {
        words.push(String::from("--image"));
        words.push(image.to_owned());
    }
    if let Some(kernel_release) = options.kernel_release.as_deref() {
        words.push(String::from("--kernel-release"));
        words.push(kernel_release.to_owned());
    }
    return words;
}
