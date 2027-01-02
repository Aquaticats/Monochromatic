//! What:
//!  The line a check prints to say which checkout and commit it ran on,
//!  and the line that says why it could not read one.
//! Why:
//!  The repository's Git wrapper refuses a command away from a checkout root,
//!  while a package task runs in the package folder,
//!  so the commit is read at the checkout root the folder tree names without asking Git there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await commitLinesOf({ worktree });
//! ```

/// Import the missing-path probe and checkout marker name.
///
/// What:
///     `CHECKOUT_MARKER_NAME`,
///     `PathKind` and `path_kind_of` answer whether a folder holds a `.git` entry.
///     Its sibling a bare string search would not match Node's `stat` error rules.
/// Why:
///     the search walks folders without asking Git and reports a path it may not look at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkoutMarkerName, pathKindOf } from './native-gate-paths.ts';
/// ```
use crate::check_results_paths::{
    CHECKOUT_MARKER_NAME,
    PathKind,
    path_kind_of,
};
/// Import the shared refusal type.
///
/// What:
///     `NativeGateError` is the sentence a person reads when a path cannot be looked at.
/// Why:
///     the TypeScript commit line rejects with its gate error for such a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;
/// Import lexical path resolution that does not require the path to exist.
///
/// What:
///     `resolve_path` makes a relative path absolute and resolves `.` and `..` without following links.
///     Its sibling `std::fs::canonicalize` follows links and requires existence.
/// Why:
///     Node's `path.resolve` behaves lexically and the checkout search starts from its answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// ```
use crate::release_smoke_paths::resolve_path;
/// Import the command outcome shape shared with the scope accounting group.
///
/// What:
///     `ScopeCommandOutcome` carries status,
///     both streams,
///     timeout flag and start problem.
///     Its sibling `std::process::Output` has no timeout flag or problem sentence.
/// Why:
///     the commit line reads the same five fields the TypeScript gate command returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateCommandOutcome = { status: number; stdout: string; stderr: string; timedOut: boolean; problem?: string };
/// ```
use crate::scope_accounting_command_outcome::ScopeCommandOutcome;
/// Import the bounded process start shared by the scope accounting group.
///
/// What:
///     `start_scope_client` starts one program without a shell,
///     waits to its deadline and captures both streams in anonymous files.
///     Its sibling `std::process::Command::output` has no deadline or output bound.
/// Why:
///     the Git query needs the repository's shared supervisor rather than an unbounded child wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await execFileAsync('git', args, { timeout: deadlineMilliseconds, killSignal: 'SIGKILL' });
/// ```
use crate::scope_accounting_program_exit::{
    StartScopeClientInput,
    start_scope_client,
};
/// Import the last-lines quotation shared by the guest script ending.
///
/// What:
///     `last_lines` returns the last ten non-empty lines trimmed with JavaScript rules.
///     Its sibling a fresh copy would duplicate that helper.
/// Why:
///     a failed Git refusal quotes the command's last lines in one sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lastLines(`${answered.stderr}\n${answered.stdout}`).join(' | ');
/// ```
use git_policy_rented_try::guest_script_step_ending::last_lines;
/// Import the Git program word and default query bound.
///
/// What:
///     `GIT_PROGRAM` is the program word `git` and `GIT_DEADLINE_MILLISECONDS` is its ten-minute bound.
///     Their siblings an absolute path or a new number would duplicate settled values.
/// Why:
///     the commit query uses the same program word and bound as the other host Git queries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gitDeadlineMilliseconds, gitProgram } from './native-gate-paths.ts';
/// ```
use git_policy_rented_try::rented_commit_git_query::{
    GIT_DEADLINE_MILLISECONDS,
    GIT_PROGRAM,
};
/// Import JavaScript-compatible trimming for the commit text.
///
/// What:
///     `javascript_trimmed` removes ECMAScript whitespace,
///     including U+FEFF.
///     Its sibling `str::trim` leaves a byte order mark in place.
/// Why:
///     Git may write surrounding whitespace that the TypeScript `.trim()` removes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commit = answered.stdout.trim();
/// ```
use monochromatic_javascript_text::trim_javascript as javascript_trimmed;
/// Import the ordered environment map passed to the child.
///
/// What:
///     `BTreeMap<String, String>` orders variables by name.
///     Its sibling `HashMap` has no stable order and prints no sorted environment.
/// Why:
///     the child receives a complete environment plus the two promptless settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environment: NodeJS.ProcessEnv = { ...process.env, ...promptlessGitSettings };
/// ```
use std::collections::BTreeMap;
/// Import path types for the marker probe and lexical resolution input.
///
/// What:
///     `Path` borrows one filesystem path.
///     Its sibling `PathBuf` owns a resolved path when the caller needs it past the call.
/// Why:
///     the marker probe checks borrowed paths and the resolver accepts a borrowed path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // path strings
/// ```
use std::path::Path;
/// Import the duration type for the child's bound.
///
/// What:
///     `Duration` holds the bound span.
///     Its sibling `u64` is the milliseconds the outcome record and fixture speak in.
/// Why:
///     the shared start takes a duration while the recorded request keeps milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadline = 600_000;
/// ```
use std::time::Duration;

/// How many characters the short commit answer carries.
///
/// What:
///     `SHORT_COMMIT_DIGITS` is the whole number ten.
///     Its sibling a literal in two formats would let the flag and its words drift.
/// Why:
///     the Git flag and the refusal step name the same short length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shortCommitDigits = 10;
/// ```
const SHORT_COMMIT_DIGITS: u64 = 10;
/// The environment variable that keeps Git from starting a password program.
///
/// What:
///     `GIT_ASKPASS_ENVIRONMENT` names `GIT_ASKPASS`.
///     Its sibling a literal in each branch would duplicate the spelling.
/// Why:
///     the child environment sets this variable empty so no helper is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GIT_ASKPASS = 'GIT_ASKPASS';
/// ```
const GIT_ASKPASS_ENVIRONMENT: &str = "GIT_ASKPASS";
/// The environment variable that keeps Git from prompting on a terminal.
///
/// What:
///     `GIT_TERMINAL_PROMPT_ENVIRONMENT` names `GIT_TERMINAL_PROMPT`.
/// Why:
///     the child environment sets this variable to `0` so no terminal prompt waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GIT_TERMINAL_PROMPT = 'GIT_TERMINAL_PROMPT';
/// ```
const GIT_TERMINAL_PROMPT_ENVIRONMENT: &str = "GIT_TERMINAL_PROMPT";

/// What the folder search found:
/// a checkout root,
/// or no folder at or above it holding a marker.
///
/// What:
///     `CheckoutRoot` is `Found` with the root path or `None`.
///     Its sibling `Option<String>` would lose the named meaning of the absent case in callers.
/// Why:
///     the caller writes a different line for a missing checkout root than for a command failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CheckoutRoot = { kind: 'found'; root: string } | { kind: 'none' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CheckoutRoot {
    /// No folder at or above the starting folder held the checkout marker.
    None,
    /// The nearest folder that held the checkout marker.
    Found {
        /// The absolute path of the checkout root.
        root: String,
    },
}

/// Seam that answers what one candidate path is for the checkout marker search.
///
/// What:
///     one method returns the path kind or the refusal of a path that cannot be looked at.
///     Its sibling a fixed function would stop a test from simulating a tree outside a checkout.
/// Why:
///     the production search reads the filesystem while tests can bound the upward walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathProbe = (path: string) => Promise<PathKind>;
/// ```
pub trait CheckoutMarkerProbe {
    /// Answer what one candidate marker path is.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pathKindOf({ path })
    /// ```
    fn kind_of(
        &self,
        path: &Path,
    ) -> Result<PathKind, NativeGateError>;
}

/// The production probe that reads filesystem metadata for each marker path.
///
/// What:
///     `RealCheckoutMarkerProbe` is a zero-sized type whose method calls `path_kind_of`.
///     Its sibling storing a folder would be a probe limited to one directory.
/// Why:
///     the production commit line needs the real filesystem probe without test state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const realProbe = { kindOf: pathKindOf };
/// ```
pub struct RealCheckoutMarkerProbe;

/// What:
///     `impl CheckoutMarkerProbe for RealCheckoutMarkerProbe` answers each marker path by asking the real filesystem through `path_kind_of`.
/// Why:
///     the production commit line needs a probe that reads the real files and holds no test state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const realProbe: CheckoutMarkerProbe = { kindOf: pathKindOf };
/// ```
impl CheckoutMarkerProbe for RealCheckoutMarkerProbe {
    /// Answer what one candidate marker path is in the real filesystem.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pathKindOf({ path })
    /// ```
    fn kind_of(
        &self,
        path: &Path,
    ) -> Result<PathKind, NativeGateError> {
        return path_kind_of(path);
    }
}

/// One Git command request a runner receives.
///
/// What:
///     `CommitCommandRequest` borrows program,
///     arguments,
///     deadline milliseconds and environment.
///     Its sibling owning cloned strings would copy the environment on every query.
/// Why:
///     the commit line builds one request and the runner reads it without taking ownership.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommitCommandRequest = { program: string; args: string[]; deadlineMilliseconds: number; environment: Record<string, string> };
/// ```
pub struct CommitCommandRequest<'a> {
    /// The program word to start.
    pub program: &'a str,
    /// The complete argument array after the program.
    pub args: &'a [String],
    /// The whole milliseconds the child may run before it is stopped.
    pub deadline_milliseconds: u64,
    /// The complete environment the child receives.
    pub environment: &'a BTreeMap<String, String>,
}

/// Seam that runs one commit query and answers its outcome.
///
/// What:
///     one method takes a borrowed request and returns the shared command outcome.
///     Its sibling calling the process directly would make fixture replay need real Git.
/// Why:
///     production starts the shared supervisor and tests inject recorded outcomes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandRunner = (request: CommitCommandRequest) => Promise<GateCommandOutcome>;
/// ```
pub trait CommitCommandRunner {
    /// Run one request and answer its outcome.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runGateCommand({ program, args, deadlineMilliseconds, environment })
    /// ```
    fn run(
        &self,
        request: &CommitCommandRequest<'_>,
    ) -> ScopeCommandOutcome;
}

/// The production runner that starts a program through the shared supervisor.
///
/// What:
///     `PlainGitCommitRunner` is a zero-sized type whose method calls `run_commit_command`.
///     Its sibling a struct holding a program would not reuse the fixed Git query shape.
/// Why:
///     the commit line needs one real command runner in production.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plainRunner = { run: runGateCommand };
/// ```
pub struct PlainGitCommitRunner;

/// What:
///     `impl CommitCommandRunner for PlainGitCommitRunner` starts the requested program through the shared supervisor
///     and answers the scope outcome.
/// Why:
///     the commit line needs one real command runner in production.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plainRunner: CommitCommandRunner = { run: (request) => runGateCommand(request) };
/// ```
impl CommitCommandRunner for PlainGitCommitRunner {
    /// Start the requested program through the shared supervisor and answer its outcome.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await runGateCommand(request)
    /// ```
    fn run(
        &self,
        request: &CommitCommandRequest<'_>,
    ) -> ScopeCommandOutcome {
        return run_commit_command(
            request.program,
            request.args,
            request.deadline_milliseconds,
            request.environment,
            None,
        );
    }
}

/// Build the words that ask Git for the short commit at a checkout.
///
/// What:
///     returns `rev-parse`,
///     `--short=<digits>` and `HEAD` as owned strings.
///     Its sibling a constant array of borrowed strings cannot format the digit count.
/// Why:
///     the argument array and the refusal step name the same three words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shortCommitWords = ['rev-parse', `--short=${String(shortCommitDigits)}`, 'HEAD'];
/// ```
fn short_commit_words() -> Vec<String> {
    // What: `format!` builds the short-length flag from the named digit count.
    // Why:  the flag and the refusal sentence must carry the same length.
    let short_flag: String = format!("--short={SHORT_COMMIT_DIGITS}");
    // What: `vec!` constructs the owned word list the command request and step share.
    // Why:  `Command` arguments are owned strings in this module's shared input shape.
    return vec![String::from("rev-parse"), short_flag, String::from("HEAD")];
}

/// Build the child environment with the two promptless Git settings.
///
/// What:
///     copies this process's environment into an ordered map and sets
///     `GIT_ASKPASS` empty and `GIT_TERMINAL_PROMPT` to `0`.
///     Its sibling mutating process environment would reach other threads.
/// Why:
///     a Git query must not ask for a password and must not change process-wide state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return { ...process.env, GIT_ASKPASS: '', GIT_TERMINAL_PROMPT: '0' };
/// ```
pub fn promptless_git_environment() -> BTreeMap<String, String> {
    // What: `std::env::vars` iterates this process's environment pairs.
    // Why:  the child inherits the caller's environment as the TypeScript object spread does.
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    for (name, value) in std::env::vars() {
        // What: `insert` stores one owned pair in the ordered map.
        // Why:  the map owns the child environment after this function returns.
        environment.insert(name, value);
    }
    // What: `insert` overlays the empty askpass program.
    // Why:  no password helper may be started by the query.
    environment.insert(String::from(GIT_ASKPASS_ENVIRONMENT), String::new());
    // What: `insert` overlays the terminal prompt setting.
    // Why:  no terminal prompt may wait with no person at the keyboard.
    environment.insert(
        String::from(GIT_TERMINAL_PROMPT_ENVIRONMENT),
        String::from("0"),
    );
    return environment;
}

/// Start one bounded command without a shell through the shared supervisor.
///
/// What:
///     starts the program with the given arguments and environment,
///     waits up to the deadline and returns status,
///     both streams,
///     timeout flag and start problem.
///     Its sibling `std::process::Command::output` waits without a bound.
/// Why:
///     the commit query and its process tests need one bounded command path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runCommitCommand({ program, args, deadlineMilliseconds, environment, workingDirectory }) {
///   const child = spawn(program, args, { env: environment, cwd: workingDirectory, stdio: ['ignore', 'pipe', 'pipe'] });
///   ...
/// }
/// ```
pub fn run_commit_command(
    program: &str,
    args: &[String],
    deadline_milliseconds: u64,
    environment: &BTreeMap<String, String>,
    working_directory: Option<&Path>,
) -> ScopeCommandOutcome {
    // What: `StartScopeClientInput` bundles the borrowed inputs the shared start takes.
    // Why:  one named input keeps the start call readable and typed.
    let input = StartScopeClientInput {
        program,
        args,
        deadline: Duration::from_millis(deadline_milliseconds),
        environment: Some(environment),
        working_directory,
    };
    // What: `start_scope_client` starts the child and waits for its exit or deadline.
    // Why:  the shared supervisor owns child stopping and output capture.
    let cleaned = start_scope_client(input);
    // What: `.output()` returns both captured streams decoded as lossy UTF-8.
    // Why:  the outcome shape copies both streams for the caller.
    let printed = cleaned.output();
    // What: construct the scope command outcome from the client's fields.
    // Why:  the commit line reads the same five fields the TypeScript gate command returns.
    return ScopeCommandOutcome {
        status: cleaned.status,
        stdout: printed.stdout,
        stderr: printed.stderr,
        timed_out: cleaned.timed_out,
        problem: cleaned.problem,
    };
}

/// The line that quotes what a failed Git query printed.
///
/// What:
///     joins the last ten non-empty lines of stderr then stdout with ` | `,
///     or `(nothing)` when it printed none.
/// Why:
///     a person reads the command's own words beside its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = lastLines(`${answered.stderr}\n${answered.stdout}`).join(' | ');
/// return said === '' ? '(nothing)' : said;
/// ```
fn said_of(answered: &ScopeCommandOutcome) -> String {
    // What: `format!` combines stderr then stdout with the newline the TypeScript adds.
    // Why:  the last-lines helper takes one combined text in that order.
    let combined: String = format!("{}\n{}", answered.stderr, answered.stdout);
    // What: `last_lines` returns the last ten non-empty trimmed lines.
    // Why:  a refusal quotes only the end of a long command output.
    let lines: Vec<String> = last_lines(combined.as_str());
    // What: `.join(" | ")` places the separator between the quoted lines.
    // Why:  the refusal prints them on one line.
    let said: String = lines.join(" | ");
    if said.is_empty() {
        // What: `String::from("(nothing)")` returns the empty-output sentence.
        // Why:  the refusal says the command printed no line rather than ending at a colon.
        return String::from("(nothing)");
    }
    return said;
}

/// Find the checkout root at or above one folder without asking Git.
///
/// What:
///     resolves the starting path lexically,
///     builds the list of folders up to the filesystem root,
///     asks the marker probe about each `.git` path and answers the nearest present one.
///     Its sibling asking Git would be refused away from the root by the wrapper.
/// Why:
///     a package task runs below the checkout root and needs the root the wrapper allows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function checkoutRootOf({ from }) {
///   const folders = [];
///   for (let folder = resolve(from); ;) { folders.push(folder); const above = resolve(folder, '..'); if (above === folder) break; folder = above; }
///   const markers = await Promise.all(folders.map(async (folder) => ({ folder, kind: await pathKindOf({ path: join(folder, checkoutMarkerName) }) })));
///   const found = markers.find((marker) => marker.kind !== 'missing');
///   return found === undefined ? { kind: 'none' } : { kind: 'found', root: found.folder };
/// }
/// ```
pub fn checkout_root_of(from: &str) -> Result<CheckoutRoot, NativeGateError> {
    return checkout_root_of_with_probe(from, &RealCheckoutMarkerProbe);
}

/// Find the checkout root using the supplied marker probe.
///
/// What:
///     does the same lexical upward walk as `checkout_root_of` but asks the borrowed probe.
///     Its sibling a hardcoded filesystem read cannot replay a tree outside any checkout.
/// Why:
///     tests replay the captured search cases through one implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// checkoutRootOfWithProbe({ from, probe });
/// ```
pub fn checkout_root_of_with_probe(
    from: &str,
    probe: &dyn CheckoutMarkerProbe,
) -> Result<CheckoutRoot, NativeGateError> {
    // What: `resolve_path` returns the lexical absolute path or an operating-system error.
    // Why:  the TypeScript `resolve` makes relative input absolute without following links.
    let resolved = resolve_path(Path::new(from));
    let absolute = match resolved {
        Ok(path) => path,
        Err(error) => {
            // What: `Err(NativeGateError::new(...))` reports the starting path that could not resolve.
            // Why:  the search cannot name folders without an absolute start.
            return Err(NativeGateError::new(format!(
                "the path {} could not be looked at, so what it is stays unknown: {}",
                from, error
            )));
        }
    };
    // What: `to_string_lossy().into_owned()` keeps the resolved path as one owned POSIX text.
    // Why:  the refusal lines and marker joins use string paths.
    let mut folder: String = absolute.to_string_lossy().into_owned();
    // What: `Vec::new` starts the ordered list of folders from the start upward.
    // Why:  the marker lookup checks the nearest folder first.
    let mut folders: Vec<String> = Vec::new();
    loop {
        // What: `.push(folder.clone())` stores one folder while keeping the walk value.
        // Why:  the found root is reported from this list.
        folders.push(folder.clone());
        // What: `join_posix` computes the folder above this one, which is the root itself at `/`.
        // Why:  the walk stops when it reaches the filesystem root.
        let above: String = git_policy_rented_try::guest_script_host_paths::join_posix(&[
            folder.clone(),
            String::from(".."),
        ]);
        if above == folder {
            break;
        }
        folder = above;
    }
    // What: `Vec::new` stores one marker kind per folder in the same order.
    // Why:  every marker is checked before the nearest present one is chosen, as `Promise.all` does.
    let mut kinds: Vec<PathKind> = Vec::new();
    for candidate in &folders {
        // What: `join` attaches the `.git` marker name to this candidate folder.
        // Why:  the probe judges the marker path itself.
        let marker_path = Path::new(candidate.as_str()).join(CHECKOUT_MARKER_NAME);
        // What: `?` returns a path refusal to the caller instead of dropping it.
        // Why:  a path that is there and cannot be looked at is not a missing marker.
        let kind: PathKind = probe.kind_of(marker_path.as_path())?;
        // What: `.push(kind)` keeps this folder's marker answer in order.
        // Why:  the first non-missing answer names the checkout root.
        kinds.push(kind);
    }
    for (index, kind) in kinds.iter().enumerate() {
        if *kind != PathKind::Missing {
            // What: `Ok(CheckoutRoot::Found { root })` returns the nearest present marker's folder.
            // Why:  a marker file or folder both mark a checkout root.
            return Ok(CheckoutRoot::Found {
                root: folders[index].clone(),
            });
        }
    }
    // What: `Ok(CheckoutRoot::None)` says no folder up to the filesystem root held a marker.
    // Why:  the caller writes the no-checkout-root refusal line from this answer.
    return Ok(CheckoutRoot::None);
}

/// The line that says which checkout and commit the checks ran on,
/// or why no commit could be read.
///
/// What:
///     uses the real filesystem marker probe and the shared supervisor Git runner.
/// Why:
///     `native-ts-checks` prints this line before its check lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await commitLinesOf({ worktree });
/// ```
pub fn commit_lines_of(worktree: &str) -> Result<Vec<String>, NativeGateError> {
    return commit_lines_of_in(worktree, &RealCheckoutMarkerProbe, &PlainGitCommitRunner);
}

/// The line that says which checkout and commit the checks ran on using supplied seams.
///
/// What:
///     finds the checkout root through the probe,
///     builds the Git request and runs it through the runner,
///     then writes the success line or the refusal sentence for each outcome.
///     Its sibling the production function fixes both seams to the real environment.
/// Why:
///     fixture tests replay the captured commit lines without a live Git or a checkout above the tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// commitLinesOfIn({ worktree, probe, runner });
/// ```
pub fn commit_lines_of_in(
    worktree: &str,
    probe: &dyn CheckoutMarkerProbe,
    runner: &dyn CommitCommandRunner,
) -> Result<Vec<String>, NativeGateError> {
    // What: `?` propagates a path lookup refusal from the marker search.
    // Why:  a path that cannot be looked at is not a missing checkout root.
    let found: CheckoutRoot = checkout_root_of_with_probe(worktree, probe)?;
    // What: `match` extracts the found root or returns the no-marker line.
    // Why:  the refusal sentence names the marker and the Git program asked.
    let root: String = match found {
        CheckoutRoot::None => {
            // What: `vec![format!(...)]` returns the one sentence naming the worktree and missing marker.
            // Why:  the command cannot ask Git without a checkout root.
            return Ok(vec![format!(
                "{worktree}: the commit could not be read: no folder at or above it holds a {CHECKOUT_MARKER_NAME}, so there is no checkout root to ask {GIT_PROGRAM} from"
            )]);
        }
        CheckoutRoot::Found {
            root,
        } => root,
    };
    // What: `short_commit_words` returns the three Git words after `-C <root>`.
    // Why:  the argument array and refusal step use the same words.
    let words: Vec<String> = short_commit_words();
    // What: `Vec::new` builds the complete argument array.
    // Why:  the child receives arguments as a list without a shell.
    let mut args: Vec<String> = vec![String::from("-C"), root.clone()];
    for word in &words {
        // What: `.push(word.clone())` appends one Git word after the checkout root.
        // Why:  each word stays separate in the child argument array.
        args.push(word.clone());
    }
    // What: `promptless_git_environment` returns this process's environment plus the two promptless settings.
    // Why:  the Git query inherits the caller's environment but never asks for a password.
    let environment: BTreeMap<String, String> = promptless_git_environment();
    // What: construct the borrowed request for the commit runner.
    // Why:  production and fixture runners both receive one typed request.
    let request = CommitCommandRequest {
        program: GIT_PROGRAM,
        args: args.as_slice(),
        deadline_milliseconds: GIT_DEADLINE_MILLISECONDS,
        environment: &environment,
    };
    // What: `runner.run` returns the command outcome.
    // Why:  the lines below are chosen from its status, timeout and problem fields.
    let answered: ScopeCommandOutcome = runner.run(&request);
    // What: `words.join(" ")` names the Git step in refusal sentences.
    // Why:  a person reads which command did not answer.
    let word_text: String = words.join(" ");
    // What: `format!` names the step and the checkout root it was asked at.
    // Why:  the refusal says where the commit was read.
    let step: String = format!("{GIT_PROGRAM} {word_text} at the checkout root {root}");
    if answered.timed_out {
        // What: `Ok(vec![format!(... )])` returns the timeout refusal line.
        // Why:  a stopped query printed nothing and the bound is named.
        return Ok(vec![format!(
            "{worktree}: the commit could not be read: {step} was still running after {GIT_DEADLINE_MILLISECONDS} ms, the bound it is given, so it was stopped and told nothing"
        )]);
    }
    if let Some(problem) = answered.problem {
        // What: `Ok(vec![format!(... )])` returns the refused-start line with its reason.
        // Why:  a command that never started is told apart from one that exited nonzero.
        return Ok(vec![format!(
            "{worktree}: the commit could not be read: {step} could not be run: {problem}"
        )]);
    }
    if answered.status != 0 {
        // What: `said_of` quotes the last non-empty lines of both streams.
        // Why:  the refusal names the status and what the command said.
        let said: String = said_of(&answered);
        // What: `Ok(vec![format!(... )])` returns the nonzero-exit refusal line.
        // Why:  a Git refusal is reported with its own words.
        return Ok(vec![format!(
            "{worktree}: the commit could not be read: {step} exited {} and said: {said}",
            answered.status
        )]);
    }
    // What: `javascript_trimmed` removes surrounding ECMAScript whitespace from stdout.
    // Why:  the TypeScript commit line trims the Git answer before printing it.
    let commit: &str = javascript_trimmed(answered.stdout.as_str());
    if commit.is_empty() {
        // What: `Ok(vec![format!(... )])` returns the empty-stdout refusal line.
        // Why:  an exit zero that printed no commit is not a commit line.
        return Ok(vec![format!(
            "{worktree}: the commit could not be read: {step} exited 0 and printed no commit"
        )]);
    }
    // What: `Ok(vec![format!(... )])` returns the one line naming the worktree and commit.
    // Why:  a log then says which checkout and commit its checks ran on.
    return Ok(vec![format!("{worktree} at {commit}")]);
}
