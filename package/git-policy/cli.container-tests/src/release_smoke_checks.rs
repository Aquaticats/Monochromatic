//! What:
//!  The three routes the wrapper's release smoke step runs and what makes one of their answers a refusal.
//! Why:
//!  The wrapper answers its help and its two root-mode selectors with lines a release install depends on,
//!  and a failed route must say which route and
//!  which answer refused the build.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { readFile, stat, symlink } from 'node:fs/promises';
//! import { join, resolve } from 'node:path';
//! import { answerTextOf } from './native-release-smoke-run.ts';
//! import { NativeReleaseSmokeError } from './native-release-smoke-error.ts';
//! ```

/// What:
///  Imports the shared refusal type and its refused-build constructor.
///  `ReleaseSmokeErrorKind` is available for callers that need the misuse distinction,
///  not for this module's route refusals alone.
/// Why:
///  The missing-executable sentence is a `NativeReleaseSmokeError`,
///  which becomes `ReleaseSmokeError::refused_build`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeReleaseSmokeError } from './native-release-smoke-error.ts';
/// ```
use crate::release_smoke_error::ReleaseSmokeError;
/// What:
///  Imports path joining and lexical resolution.
///  `PathBuf` owns joined paths;
///  `&Path` is the borrowed sibling used to read them without copying.
/// Why:
///  The symlink sits beside the caller's link folder and the executable path is
///  resolved before linking so a relative input still links correctly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join, resolve } from 'node:path';
/// ```
use crate::release_smoke_paths::resolve_path;
/// What:
///  Imports the outcome record and its answer summary.
///  The sibling `run_command` is not called directly by the checks;
///  callers pass a runner closure,
///  which is how controls substitute a stand-in.
/// Why:
///  `check_findings` quotes `answer_text_of`,
///  and `carries_line` reads the two stream fields of `CommandOutcome`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GateCommandOutcome } from './native-gate-run.ts';
/// import { answerTextOf } from './native-release-smoke-run.ts';
/// ```
use crate::release_smoke_running_a_command::{
    CommandOutcome,
    answer_text_of,
};
/// What:
///  Imports formatting and error traits for the module's error enum.
///  The sibling `std::io::Error` is the host failure the enum can carry in its source chain.
/// Why:
///  A filesystem failure while looking at the binary is not a refused build,
///  and the enum keeps it separate while still being returnable through the `?` operator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in; rethrown errors need no import.
/// ```
use std::fmt;
/// What:
///  Imports filesystem operations for regular-file inspection and the ZED history event symlink.
///  `std::os::unix::fs::symlink` is imported separately below;
///  it is the Unix sibling of a Windows symlink call that this Linux-only sidecar omits.
/// Why:
///  The checks start the binary through a link named after the history event,
///  and a missing path is refused before any route starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stat, symlink } from 'node:fs/promises';
/// ```
use std::fs;
/// What:
///  Imports `Path` and `PathBuf` for the binary,
///  link and route paths.
///  The sibling `&str` cannot represent a native path without lossy conversion.
/// Why:
///  The route records and the symlink calls take owned and borrowed paths rather
///  than flattened text alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join, resolve } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `COMMAND_WORD` is the wrapper's own command word,
///  which the help route hands to the executable first.
/// Why:
///  Both the help line and the root-mode words route are derived from it,
///  so a rename changes one constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const commandWord = 'monochromatic-git-policy-cli';
/// ```
pub const COMMAND_WORD: &str = "monochromatic-git-policy-cli";

/// What:
///  `ROOT_MODE_GROUP_WORD` is the group word both root-mode selectors spell.
/// Why:
///  The words route passes it after the command word and the root-mode line prefix repeats it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const rootModeGroupWord = 'zfs-root';
/// ```
pub const ROOT_MODE_GROUP_WORD: &str = "zfs-root";

/// What:
///  `VERSION_WORD` is the option that prints a build's version.
/// Why:
///  Both root-mode routes start with it and the route names quote it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const versionWord = '--version';
/// ```
pub const VERSION_WORD: &str = "--version";

/// What:
///  `HELP_WORD` is the option that prints the wrapper's help.
/// Why:
///  The first route runs it after the command word and its route name names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const helpWord = '--help';
/// ```
pub const HELP_WORD: &str = "--help";

/// What:
///  `HELP_LINE_PREFIX` is the beginning every line of the wrapper's own help must carry.
/// Why:
///  A program that answers another program's help must fail the route.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const helpLinePrefix: string = `Usage: git ${commandWord}`;
/// ```
pub const HELP_LINE_PREFIX: &str = "Usage: git monochromatic-git-policy-cli";

/// What:
///  `ROOT_MODE_VERSION_LINE_PREFIX` is the prefix a root-mode version line must carry,
///  including the space after the group word.
/// Why:
///  The mode word alone is not an answer,
///  and the version must follow it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const rootModeVersionLinePrefix: string = `${commandWord} ${rootModeGroupWord} `;
/// ```
pub const ROOT_MODE_VERSION_LINE_PREFIX: &str = "monochromatic-git-policy-cli zfs-root ";

/// What:
///  `ZEDLET_START_NAME` is the history event's own file name,
///  the one start name that selects a root mode without arguments.
/// Why:
///  The ZED route runs through a symlink with this last path component,
///  and a control holds it to the wrapper's own constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const zedletStartName = 'history_event-mount_git_worktree_clone_datasets';
/// ```
pub const ZEDLET_START_NAME: &str = "history_event-mount_git_worktree_clone_datasets";

/// What:
///  `RouteNames` holds the three route names a failed run and a report spell.
///  `String` owns the derived sentences;
///  `&'static str` cannot hold text built from several constants at run time.
/// Why:
///  Each name is derived from the word constants so a rename renames the reported line too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const routeNames: { readonly help: string; readonly zedletName: string; readonly rootModeWords: string } = {
///   help: `the wrapper answers ${helpWord} with its own command`,
///   zedletName: `a start named ${zedletStartName} answers ${versionWord} as the root modes`,
///   rootModeWords: `the words ${commandWord} ${rootModeGroupWord} answer ${versionWord} as the root modes`,
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RouteNames {
    /// The wrapper's own help route.
    pub help: String,
    /// The route through a start named after the ZED history event.
    pub zedlet_name: String,
    /// The route through the root modes' argument words.
    pub root_mode_words: String,
}

/// What:
///  `route_names` derives the three route names from the constant words.
/// Why:
///  Tests and reports compare these strings with the captured TypeScript names without a second hard-coded copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// routeNames
/// ```
pub fn route_names() -> RouteNames {
    // `format!` derives each route name from the word constants.
    return RouteNames {
        help: format!("the wrapper answers {HELP_WORD} with its own command"),
        zedlet_name: format!(
            "a start named {ZEDLET_START_NAME} answers {VERSION_WORD} as the root modes"
        ),
        root_mode_words: format!(
            "the words {COMMAND_WORD} {ROOT_MODE_GROUP_WORD} answer {VERSION_WORD} as the root modes"
        ),
    };
}

/// What:
///  `SmokeCheck` is one route:
///  its name,
///  the program it starts,
///  the exact arguments handed to it,
///  the line prefix it must print and the whole line it must print when the caller named the expected release.
///  `Vec<String>` keeps each argument whole instead of a shell-shaped `String`,
///  and `Option<String>` records whether a whole-line comparison applies.
/// Why:
///  A route is started from its full argument array so no shell reads a word,
///  and both prefix and exact-line checks read this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SmokeCheck = {
///   readonly name: string;
///   readonly program: string;
///   readonly arguments: readonly string[];
///   readonly requiredLinePrefix: string;
///   readonly requiredLine?: string;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SmokeCheck {
    /// What the route proves,
    /// as a failed run names it.
    pub name: String,
    /// The program the route starts.
    pub program: String,
    /// The words handed to it,
    /// each kept whole.
    pub arguments: Vec<String>,
    /// The start of the line standard output or standard error must carry.
    pub required_line_prefix: String,
    /// The whole line that must be carried when the expected release is known.
    pub required_line: Option<String>,
}

/// What:
///  `SmokeFinding` is one way the smoke step refused a build,
///  named by the route that refused it and the sentence a person acts on.
///  Its sibling shape would be a bare sentence,
///  which would lose which of the three routes failed.
/// Why:
///  The top-level command prints each finding as `<name>: <reason>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SmokeFinding = { readonly name: string; readonly reason: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SmokeFinding {
    /// The route name that refused the build.
    pub name: String,
    /// What the route answered instead,
    /// in the words a person acts on.
    pub reason: String,
}

/// What:
///  `SmokeVerdict` gathers the routes that answered what they must and every refusal,
///  both in route order.
///  `Vec` owns both lists because the caller reports them after the routes end.
/// Why:
///  One refusal must never hide the next,
///  and the caller branches on whether `refused` is empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SmokeVerdict = { readonly answered: readonly SmokeCheck[]; readonly refused: readonly SmokeFinding[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SmokeVerdict {
    /// The routes that answered what they must,
    /// in route order.
    pub answered: Vec<SmokeCheck>,
    /// Every way a route refused the build,
    /// in route order.
    pub refused: Vec<SmokeFinding>,
}

/// What:
///  `SmokeCommandRunner` is the callback that starts one route and returns its outcome.
///  A trait object is used instead of a generic parameter so the public
///  function accepts any closure or struct without monomorphizing callers;
///  the sibling style would be a concrete process call that controls could not replace.
/// Why:
///  The checks' controls run a stand-in where a route's words are the subject,
///  so no control needs a real build of the wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SmokeCommandRunner = (options: { readonly program: string; readonly args: readonly string[] }) => Promise<GateCommandOutcome>;
/// ```
pub type SmokeCommandRunner = dyn Fn(&str, &[String]) -> CommandOutcome;

/// What:
///  `ReleaseSmokeChecksError` is either a refused build or a host filesystem
///  failure while inspecting the binary or making its link.
///  `Refused` carries the stable TypeScript refusal type;
///  `Host` carries the `std::io::Error` sibling that the TypeScript rethrows unchanged.
/// Why:
///  A failed stat that is not a missing path is this host's failure,
///  while a missing path is one sentence about the input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // NativeReleaseSmokeError is thrown for a missing path; other fs errors are rethrown.
/// ```
#[derive(Debug)]
pub enum ReleaseSmokeChecksError {
    /// The smoke step refused the build.
    Refused(
        /// The refusal naming why the smoke step refused the build.
        ReleaseSmokeError,
    ),
    /// The host failed while inspecting or linking the binary.
    Host(
        /// The host filesystem failure dropped into this checks error.
        std::io::Error,
    ),
}

/// Exposes the refused-build error when this value is that variant,
/// so callers read its kind and sentence.
impl ReleaseSmokeChecksError {
    /// What:
    ///  `refused` borrows the refused-build error when this value is that variant.
    /// Why:
    ///  Tests and callers read the refusal kind and sentence without matching the host variant each time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function refused(error: unknown): NativeReleaseSmokeError | undefined
    /// ```
    pub fn refused(&self) -> Option<&ReleaseSmokeError> {
        // `match` returns the inner refusal only for the `Refused` variant.
        return match self {
            ReleaseSmokeChecksError::Refused(error) => Some(error),
            ReleaseSmokeChecksError::Host(_) => None,
        };
    }
}

/// Prints the sentence of whichever refusal this checks error carries.
impl fmt::Display for ReleaseSmokeChecksError {
    /// Writes the inner refused-build or host error's own sentence into the formatter.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // `match` writes the sentence each variant carries.
        return match self {
            ReleaseSmokeChecksError::Refused(error) => fmt::Display::fmt(error, formatter),
            ReleaseSmokeChecksError::Host(error) => fmt::Display::fmt(error, formatter),
        };
    }
}

/// Exposes the inner host error as the cause so error chains keep why the filesystem call failed.
impl std::error::Error for ReleaseSmokeChecksError {
    /// What:
    ///  `source` exposes the inner host error so error chains keep the cause.
    /// Why:
    ///  The sidecar's error convention is an enum implementing `source`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // new Error(message, { cause })
    /// ```
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        // `match` returns the stored cause for the host variant only.
        return match self {
            ReleaseSmokeChecksError::Refused(_) => None,
            ReleaseSmokeChecksError::Host(error) => Some(error),
        };
    }
}

/// What:
///  `carries_line` tells whether any line of either output stream starts with a prefix.
///  `&CommandOutcome` borrows the outcome because the check only reads its two streams.
/// Why:
///  The help and root-mode routes are judged by the beginning of one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function carriesLine({ outcome, prefix }) {
///   return [outcome.stdout, outcome.stderr].some(text => text.split('\n').some(line => line.startsWith(prefix)));
/// }
/// ```
pub fn carries_line(
    outcome: &CommandOutcome,
    prefix: &str,
) -> bool {
    // `split('\n')` treats each stream as the TypeScript does, line by line.
    let stdout_has_line: bool = outcome
        .stdout
        .split('\n')
        .any(|line| return line.starts_with(prefix));
    if stdout_has_line {
        return true;
    }
    // `any` answers whether standard error has a matching line.
    return outcome
        .stderr
        .split('\n')
        .any(|line| return line.starts_with(prefix));
}

/// What:
///  `carries_exact_line` tells whether any line of either stream is exactly a line.
/// Why:
///  A root-mode route given an expected release must answer that whole line,
///  which a prefix alone would pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function carriesExactLine({ outcome, line }) {
///   return [outcome.stdout, outcome.stderr].some(text => text.split('\n').some(candidate => candidate === line));
/// }
/// ```
pub fn carries_exact_line(
    outcome: &CommandOutcome,
    line: &str,
) -> bool {
    // `any` finds an exactly equal line in standard output first.
    let stdout_has_line: bool = outcome
        .stdout
        .split('\n')
        .any(|candidate| return candidate == line);
    if stdout_has_line {
        return true;
    }
    // `any` checks standard error for the same whole line.
    return outcome
        .stderr
        .split('\n')
        .any(|candidate| return candidate == line);
}

/// What:
///  `check_findings` judges one route's outcome:
///  it must have exited zero and printed the required line by prefix or exactly.
///  `Vec` owns every finding because a nonzero exit and a missing line are two separate refusals.
/// Why:
///  The shell step this replaces failed on either a nonzero exit or a missing line,
///  and a report must name both when both occurred.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function checkFindings({ check, outcome }) {
///   const findings = [];
///   if (outcome.status !== 0) findings.push({ name: check.name, reason: `exited with status ${outcome.status}: ${answerTextOf({ outcome })}` });
///   if (check.requiredLine === undefined) {
///     if (!carriesLine({ outcome, prefix: check.requiredLinePrefix })) findings.push(...);
///     return findings;
///   }
///   if (!carriesExactLine({ outcome, line: check.requiredLine })) findings.push(...);
///   return findings;
/// }
/// ```
pub fn check_findings(
    check: &SmokeCheck,
    outcome: &CommandOutcome,
) -> Vec<SmokeFinding> {
    // `Vec::new` makes an empty finding list for a passing route.
    let mut findings: Vec<SmokeFinding> = Vec::new();
    if outcome.status != 0 {
        // `format!` names the status and quotes what the route printed.
        findings.push(SmokeFinding {
            name: check.name.clone(),
            reason: format!(
                "exited with status {}: {}",
                outcome.status,
                answer_text_of(outcome)
            ),
        });
    }
    // `as_deref` views the optional required line as a borrowed `Option<&str>`.
    if let Some(required_line) = check.required_line.as_deref() {
        if !carries_exact_line(outcome, required_line) {
            // `format!` quotes the whole line the route had to carry.
            findings.push(SmokeFinding {
                name: check.name.clone(),
                reason: format!(
                    "printed no line equal to \"{required_line}\": {}",
                    answer_text_of(outcome)
                ),
            });
        }
        return findings;
    }
    if !carries_line(outcome, check.required_line_prefix.as_str()) {
        // `format!` quotes the required prefix and what the route printed.
        findings.push(SmokeFinding {
            name: check.name.clone(),
            reason: format!(
                "printed no line starting \"{}\": {}",
                check.required_line_prefix,
                answer_text_of(outcome)
            ),
        });
    }
    // `findings` returns empty for a route that answered what it must.
    return findings;
}

/// What:
///  `smoke_checks` builds the three routes for one binary,
///  its link and an optional expected release.
///  `&Path` borrows both paths because the function only copies them into the owned route records.
/// Why:
///  The routes are always run in the same order:
///  help,
///  the ZED history event's name,
///  and the root modes' words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function smokeChecks({ programPath, linkPath, expectedVersion }) {
///   const requiredRootModeLine = expectedVersion === undefined ? undefined : `${rootModeVersionLinePrefix}${expectedVersion}`;
///   return [ ...help, ...zedlet, ...rootModeWords ];
/// }
/// ```
pub fn smoke_checks(
    program_path: &Path,
    link_path: &Path,
    expected_version: Option<&str>,
) -> Vec<SmokeCheck> {
    // `map` derives the whole required root-mode line only when a release was named.
    let required_root_mode_line: Option<String> =
        expected_version.map(|version| format!("{ROOT_MODE_VERSION_LINE_PREFIX}{version}"));
    // `to_string_lossy` converts a native path into the owned text the route records hold.
    let program_text: String = program_path.to_string_lossy().into_owned();
    // `to_string_lossy` converts the link path for the ZED route's program field.
    let link_text: String = link_path.to_string_lossy().into_owned();
    // `route_names` derives the names from the word constants.
    let names: RouteNames = route_names();
    // `vec!` builds the three route records in their fixed order.
    let checks: Vec<SmokeCheck> = vec![
        SmokeCheck {
            name: names.help,
            program: program_text.clone(),
            // `vec!` builds the owned argument list for this route.
            arguments: vec![String::from(COMMAND_WORD), String::from(HELP_WORD)],
            required_line_prefix: String::from(HELP_LINE_PREFIX),
            required_line: None,
        },
        SmokeCheck {
            name: names.zedlet_name,
            program: link_text,
            arguments: vec![String::from(VERSION_WORD)],
            required_line_prefix: String::from(ROOT_MODE_VERSION_LINE_PREFIX),
            required_line: required_root_mode_line.clone(),
        },
        SmokeCheck {
            name: names.root_mode_words,
            program: program_text,
            arguments: vec![
                String::from(COMMAND_WORD),
                String::from(ROOT_MODE_GROUP_WORD),
                String::from(VERSION_WORD),
            ],
            required_line_prefix: String::from(ROOT_MODE_VERSION_LINE_PREFIX),
            required_line: required_root_mode_line,
        },
    ];
    // `checks` holds the three route records in order.
    return checks;
}

/// What:
///  `is_regular_file` answers whether a path is a regular file,
///  treating a missing path or a non-directory parent as false.
///  `std::fs::metadata` follows links,
///  as Node's `stat` does.
/// Why:
///  The checks refuse a path where no executable is before starting any route.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function isRegularFile({ programPath }) {
///   try { return (await stat(programPath)).isFile(); }
///   catch (error) { if (isMissingPathError({ error })) return false; throw error; }
/// }
/// ```
fn is_regular_file(path: &Path) -> Result<bool, ReleaseSmokeChecksError> {
    // `metadata` answers the kind of the entry the path names.
    let result = fs::metadata(path);
    // `match` maps a missing path to false and any other failure to a host error.
    return match result {
        Ok(metadata) => Ok(metadata.is_file()),
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound
                || error.kind() == std::io::ErrorKind::NotADirectory
            {
                return Ok(false);
            }
            // `Err` returns the host failure unchanged, as the TypeScript rethrows it.
            Err(ReleaseSmokeChecksError::Host(error))
        }
    };
}

/// What:
///  `refuse_unless_file` refuses a path that is not a regular file with one
///  sentence naming the input and what a release archive holds.
/// Why:
///  A missing binary is one sentence about the input rather than three failed routes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function refuseUnlessFile({ programPath }) {
///   if (await isRegularFile({ programPath })) return;
///   throw new NativeReleaseSmokeError(
///     `the smoke step was handed ${programPath}, which is not a file: a release archive holds one executable, and the build step leaves it at the path the step names`,
///   );
/// }
/// ```
fn refuse_unless_file(program_path: &Path) -> Result<(), ReleaseSmokeChecksError> {
    // `?` propagates a host stat failure, leaving a false answer for the refusal below.
    if is_regular_file(program_path)? {
        // `()` marks the path accepted.
        return Ok(());
    }
    // `to_string_lossy` prints the path the caller handed in.
    let path_text: String = program_path.to_string_lossy().into_owned();
    // `format!` builds the exact TypeScript sentence.
    let message: String = format!(
        "the smoke step was handed {path_text}, which is not a file: a release archive holds one executable, and the build step leaves it at the path the step names"
    );
    // `Err` returns the refused-build variant.
    return Err(ReleaseSmokeChecksError::Refused(
        ReleaseSmokeError::refused_build(message),
    ));
}

/// What:
///  `run_release_smoke_checks` resolves the binary,
///  links the ZED history event's name to it,
///  runs all three routes through the supplied runner and returns the verdict.
///  The runner is a borrowed trait object so controls can hand in a stand-in without building a wrapper.
/// Why:
///  The ZED name is the one selector no argument can reach,
///  so the check runs a symlink the same way the release install does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function runReleaseSmokeChecks({ binaryPath, linkDirectory, runCommand, expectedVersion }) {
///   const programPath = resolve(binaryPath);
///   await refuseUnlessFile({ programPath });
///   const linkPath = join(resolve(linkDirectory), zedletStartName);
///   await symlink(programPath, linkPath);
///   const answered = await Promise.all(smokeChecks(...).map(async check => ({ check, outcome: await runCommand({ program: check.program, args: check.arguments }) })));
///   const verdict = { answered: [], refused: [] };
///   for (const { check, outcome } of answered) { ... }
///   return verdict;
/// }
/// ```
pub fn run_release_smoke_checks(
    binary_path: &Path,
    link_directory: &Path,
    run_command: &SmokeCommandRunner,
    expected_version: Option<&str>,
) -> Result<SmokeVerdict, ReleaseSmokeChecksError> {
    // `resolve_path` makes the binary absolute before inspecting or linking it.
    let program_path: PathBuf = resolve_path(binary_path).map_err(ReleaseSmokeChecksError::Host)?;
    // `?` stops on a refused path or a host stat failure before any route runs.
    refuse_unless_file(program_path.as_path())?;
    // `resolve_path` normalizes the link folder before joining the history event name.
    let link_folder: PathBuf =
        resolve_path(link_directory).map_err(ReleaseSmokeChecksError::Host)?;
    // `join` creates the link's path whose last component is the ZED history event name.
    let link_path: PathBuf = link_folder.join(ZEDLET_START_NAME);
    // `symlink` places the link beside the binary's own path, as the release install does.
    std::os::unix::fs::symlink(program_path.as_path(), link_path.as_path())
        .map_err(ReleaseSmokeChecksError::Host)?;
    // `smoke_checks` builds the three routes with the absolute program and link paths.
    let checks: Vec<SmokeCheck> = smoke_checks(
        program_path.as_path(),
        link_path.as_path(),
        expected_version,
    );
    // `Vec::new` collects the routes that answered what they must.
    let mut answered: Vec<SmokeCheck> = Vec::new();
    // `Vec::new` collects every finding in route order.
    let mut refused: Vec<SmokeFinding> = Vec::new();
    for check in checks {
        // `run_command` starts this route through the caller's runner and returns its outcome.
        let outcome: CommandOutcome =
            run_command(check.program.as_str(), check.arguments.as_slice());
        // `check_findings` judges the route's status and required line.
        let findings: Vec<SmokeFinding> = check_findings(&check, &outcome);
        if findings.is_empty() {
            // `push` records a route that answered what it must.
            answered.push(check);
            continue;
        }
        // `extend` keeps every finding this route produced, in order.
        refused.extend(findings);
    }
    // `Ok` returns the verdict with answered and refused routes in order.
    return Ok(SmokeVerdict {
        answered,
        refused,
    });
}

/// What:
///  Declares the sibling tests for the captured route-check cases.
/// Why:
///  Each route,
///  line check,
///  verdict and refusal path is held by a test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './native-release-smoke-checks.unit.test.ts';
/// ```
#[cfg(test)]
#[path = "release_smoke_checks_tests.rs"]
mod release_smoke_checks_tests;

/// What:
///  Declares the sibling tests for verdicts,
///  source guards and the real archive control.
/// Why:
///  Those controls run whole the three-route verdict and need their own file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './native-release-smoke-checks.unit.test.ts';
/// ```
#[cfg(test)]
#[path = "release_smoke_checks_verdict_tests.rs"]
mod release_smoke_checks_verdict_tests;
