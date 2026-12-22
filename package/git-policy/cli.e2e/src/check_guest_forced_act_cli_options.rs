//! Command-line options of the forced-act guest driver.
//!
//! What:
//!  Parses the step word and the shared flags with `clap`,
//!  keeps the first
//!  occurrence of each repeated flag as the legacy scan did,
//!  and adds the
//!  driver's `--image` and `--kernel-release` flags.
//! Why:
//!  The driver keeps its existing step and shared flags,
//!  its `--name` and
//!  `--log-dir` defaults and its extra recipe flags while clap rejects a
//!  mistyped flag or missing value before any guest step.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const chosen = guestDriverOptions({ argv, defaultName: 'forced-act', defaultLogDir });
//! const image = flagWord({ read, flag: '--image', fallback: '' });
//! ```

use crate::check_guest_forced_act_constants::DEFAULT_NAME;
use crate::check_guest_forced_act_error::CheckGuestForcedActError;
use clap::ArgAction;
use clap::Parser;
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
use std::ops::Deref;
use std::path::Component;
use std::path::Path;
use std::path::PathBuf;

/// What:
///  The parsed flag words after the step,
///  with repeated flags kept in order.
/// Why:
///  The legacy driver reads the first occurrence of each flag,
///  so an appended
///  list lets the conversion choose it.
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
///  The legacy driver takes the first word as its step even when it begins
///  with a hyphen.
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
///  while the recipe steps also
///  need `--image` and `--kernel-release`.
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

impl Deref for ForcedActOptions {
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
