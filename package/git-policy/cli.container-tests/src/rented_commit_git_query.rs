//! What:
//!  The bounded,
//!  promptless host Git queries a rented commit step makes.
//! Why:
//!  Every query runs one argument array with no shell and no password prompt,
//!  and returns its status and standard output so an unanswered remote is told apart
//!  from a remote that answered with no matching ref.
//!  The query seam is a small trait so tests can inject a stand-in Git and call no network.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await gitQueryOutcomeOf({ root, args: ['rev-parse', 'HEAD'] });
//! ```

/// Import the shared bounded child runner.
/// What:
///     `output_of_within_bound` starts one program with output kept in anonymous files,
///     ends it at a duration ceiling,
/// and returns its exit status and captured output.
///     Its sibling `Command::output` would block with no ceiling.
/// Why:
///     a Git query must end at a bound and must not be run directly by this sidecar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGateCommand } from './native-gate-run.ts';
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
/// Import the program builder for one child.
/// What:
///     `std::process::Command` owns the program name,
/// arguments and child-only environment.
///     Its sibling `std::process::Child` is a started process,
/// not the description of one.
/// Why:
///     building the command first lets the shared runner attach pipes and start it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // execFile(program, args, { env, timeout })
/// ```
use std::process::Command;
/// Import the span type for the query deadline.
/// What:
///     `Duration` holds a span of time;
/// its sibling `Instant` holds a clock reading.
/// Why:
///     the shared runner takes a ceiling span,
/// not a wall-clock timestamp.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const timeout = 600_000;
/// ```
use std::time::Duration;

/// What:
///     `GIT_PROGRAM` is the word `git`,
///     found through the caller's search path.
///     Its sibling an absolute path would skip the search order and the wrapper on it.
/// Why:
///     the TypeScript Git lines and host queries all name this one program word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const gitProgram = 'git';
/// ```
pub const GIT_PROGRAM: &str = "git";

/// What:
///     `GIT_DEADLINE_MILLISECONDS` is the bound one host Git query may take.
///     Its sibling seconds would only multiply the same value.
/// Why:
///     the TypeScript `gitDeadlineMilliseconds` names this bound and no query waits forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const gitDeadlineMilliseconds = 600_000;
/// ```
pub const GIT_DEADLINE_MILLISECONDS: u64 = 600_000;

/// What:
///     `GitQueryOutcome` is the exit status and standard output of one Git query.
///     Its siblings would carry standard error (not read by these decisions) or an error value.
/// Why:
///     a failed remote query is an `Unanswered` answer,
///     while a zero query with no ref is `Read`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GitQueryOutcome = { status: number; stdout: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitQueryOutcome {
    /// What:
    ///     `status` is the exit code,
    ///     or `-1` when the bound stopped the query or its start failed.
    ///     Its sibling `Option<i32>` would make callers unwrap an absent status.
    /// Why:
    ///     the TypeScript outcome uses `-1` for a timed-out query.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// status: number; // -1 when timed out
    /// ```
    pub status: i32,
    /// What:
    ///     `stdout` is the owned UTF-8 standard output text.
    ///     Its sibling `&str` would borrow a child buffer that is gone.
    /// Why:
    ///     callers split and trim this text after the query returns.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stdout: string;
    /// ```
    pub stdout: String,
}

/// What:
///     `GitQueries` is the seam through which a rented commit step asks Git one question.
///     Its siblings are a concrete program struct (cannot answer from fixtures) or a closure per call.
/// Why:
///     production passes `PlainGit` and tests pass a recorded stand-in with no network.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface GitQueries {
///   query(root: string, args: string[]): Promise<GitQueryOutcome>;
/// }
/// ```
pub trait GitQueries {
    /// Ask one question in a worktree and return its status and standard output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// query(root, args): Promise<GitQueryOutcome>
    /// ```
    fn query(
        &self,
        root: &str,
        args: &[&str],
    ) -> GitQueryOutcome;
}

/// What:
///     `PlainGit` starts an actual Git program with child-only environment changes.
///     Its siblings are a record-only stand-in and a hardcoded program name.
/// Why:
///     production needs the plain `git` word,
///     and tests need an isolated HOME and a stand-in program
///     without changing the test process's environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environment = { ...process.env, ...extra };
/// ```
pub struct PlainGit {
    /// What:
    ///     `program` is the program word to start,
    ///     `git` in production.
    ///     Its sibling a fixed constant would stop tests from injecting a stand-in.
    /// Why:
    ///     the injected stand-in is a program in a disposable folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const program = 'git';
    /// ```
    program: String,
    /// What:
    ///     `environment` lists variables set on the child only.
    ///     Its sibling `process.env` mutation would leak into other tests in the same process.
    /// Why:
    ///     disposable fixtures give their Git its own HOME and XDG folders.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const environment: Record<string, string> = {};
    /// ```
    environment: Vec<(String, String)>,
    /// What:
    ///     `remove_environment` lists variable names removed from the child environment.
    ///     Its sibling setting them empty would leave a named session place present.
    /// Why:
    ///     a fixture child must not inherit this session's bus address.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// delete childEnvironment['DBUS_SESSION_BUS_ADDRESS'];
    /// ```
    remove_environment: Vec<String>,
}

/// Constructors for the actual Git program.
impl PlainGit {
    /// What:
    ///     `new` builds the production query runner for the word `git`.
    /// Why:
    ///     callers do not repeat the default program and empty environment lists.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new PlainGit('git', {}, []);
    /// ```
    pub fn new() -> Self {
        return Self {
            // What: `to_string` allocates the owned program name from the borrowed constant.
            // Why:  the struct owns its fields past the call.
            program: GIT_PROGRAM.to_string(),
            // What: `Vec::new` makes an empty owned list of environment changes.
            // Why:  production inherits the caller's environment and adds only the two prompt settings.
            environment: Vec::new(),
            remove_environment: Vec::new(),
        };
    }

    /// What:
    ///     `with_environment` builds one runner with child-only environment additions and removals.
    /// Why:
    ///     a disposable fixture or a stand-in program runs with its own HOME,
    ///     runtime folder and PATH.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new PlainGit(program, environment, removeEnvironment);
    /// ```
    pub fn with_environment(
        program: &str,
        environment: Vec<(String, String)>,
        remove_environment: Vec<String>,
    ) -> Self {
        return Self {
            // What: this `to_string` allocates the injected program word into the owned field.
            // Why:  the runner outlives the borrowed constructor argument.
            program: program.to_string(),
            environment,
            remove_environment,
        };
    }
}

/// Use the production query runner when a default value is asked for.
impl Default for PlainGit {
    /// Build the plain `git` runner with an empty child environment override list.
    fn default() -> Self {
        return Self::new();
    }
}

/// Ask Git through the plain runner.
impl GitQueries for PlainGit {
    /// Run one bounded promptless query in the worktree.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const { status, stdout } = await runGateCommand({ program: 'git', args: ['-C', root, ...args], deadlineMilliseconds: 600_000, environment: { ...process.env, GIT_ASKPASS: '', GIT_TERMINAL_PROMPT: '0' } });
    /// ```
    fn query(
        &self,
        root: &str,
        args: &[&str],
    ) -> GitQueryOutcome {
        // What: `Command::new` creates the child description without starting it yet.
        // Why:  the shared runner attaches output files before it starts the child.
        let mut command: Command = Command::new(self.program.as_str());
        // What: arg borrows each argument as a separate child word; no shell parses them.
        // Why:  a path with spaces stays one argument.
        command.arg("-C");
        command.arg(root);
        // What: `for` iterates over the borrowed Git words after `-C <root>`.
        // Why:  each word remains separate in the child argument array.
        for word in args {
            command.arg(word);
        }
        // What: `for` iterates over the injected child-only variables as borrowed pairs.
        // Why:  HOME and XDG isolation must not reach this process.
        for (name, value) in &self.environment {
            command.env(name, value);
        }
        // What: `for` removes each named inherited variable from the child only.
        // Why:  the fixture child inherits no session bus address.
        for name in &self.remove_environment {
            command.env_remove(name);
        }
        // What: `env` sets the two promptless settings on the child after inherited values.
        // Why:  Git and Git LFS must neither ask a password program nor ask on a terminal.
        command.env("GIT_ASKPASS", "");
        command.env("GIT_TERMINAL_PROMPT", "0");
        // What: `Duration::from_millis` turns the public bound into the span the runner takes.
        // Why:  a Git query that never answers is ended at this ceiling.
        let bound: Duration = Duration::from_millis(GIT_DEADLINE_MILLISECONDS);
        // What: `match` extracts the captured output or the runner error.
        // Why:  both a timed-out and an unstartable query answer status `-1`, as TypeScript does.
        match output_of_within_bound(&mut command, bound) {
            Ok(output) => {
                // What: `code` reads the exit status; `unwrap_or(-1)` substitutes `-1` when a signal ended it.
                // Why:  the TypeScript status field is also `-1` when no exit code exists.
                let status: i32 = output.status.code().unwrap_or(-1);
                // What: `from_utf8_lossy` decodes captured bytes; `into_owned` makes the text owned.
                // Why:  Git output may hold bytes outside UTF-8 and the TypeScript decoding replaces them.
                let stdout: String = String::from_utf8_lossy(&output.stdout).into_owned();
                // What: construct the success outcome record and return it.
                // Why:  callers read both status and standard output.
                return GitQueryOutcome {
                    status,
                    stdout,
                };
            }
            Err(_) => {
                // What: construct the refused outcome record with status `-1` and empty stdout.
                // Why:  a refused start or a reached ceiling is an unanswered query.
                return GitQueryOutcome {
                    status: -1,
                    // What: `String::new` makes an empty owned output text.
                    // Why:  no child output was captured.
                    stdout: String::new(),
                };
            }
        }
    }
}

/// Ask the injected query seam for one bounded Git answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await gitQueryOutcomeOf({ root, args });
/// ```
pub fn git_query_outcome_of<G: GitQueries + ?Sized>(
    git: &G,
    root: &str,
    args: &[&str],
) -> GitQueryOutcome {
    return git.query(root, args);
}

/// Read one Git configuration setting,
/// or nothing when it is absent or empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const value = await gitSettingOf({ root, key });
/// ```
pub fn git_setting_of<G: GitQueries + ?Sized>(
    git: &G,
    root: &str,
    key: &str,
) -> Option<String> {
    // What: `query` asks for one setting by name and returns its trimmed candidate text.
    // Why:  `--get` reads exactly one key and never lists configuration.
    let outcome: GitQueryOutcome = git.query(root, &["config", "--get", key]);
    if outcome.status != 0 {
        // What: `None` records that no value was found.
        // Why:  the TypeScript sentinel NOT_FOUND collapses into this absent value.
        return None;
    }
    // What: `trim` borrows the value without its surrounding whitespace.
    // Why:  Git prints the setting with a trailing newline.
    let value: &str = outcome.stdout.trim();
    if value.is_empty() {
        // What: `None` again records absence for an empty answer.
        // Why:  the TypeScript lookup treats an empty value as not found.
        return None;
    }
    // What: `Some` wraps the owned setting text; `to_string` allocates it from the trimmed view.
    // Why:  the outcome buffer is dropped when this function returns.
    return Some(value.to_string());
}
