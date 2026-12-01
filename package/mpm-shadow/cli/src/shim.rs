//! What:
//! The shadow mode:
//! when the binary is started as `mpm`,
//! it finds the real `mpm` on PATH,
//! runs it as a child
//!           with the arguments untouched,
//! waits for it,
//! deletes the superseded cached copies of this repository's own
//!           crates,
//! and exits with the child's own status.
//! Why:
//! The prune must run after mpm finishes,
//! so the process cannot replace itself with mpm;
//! it has to wait.
//!           The prune runs after every run,
//! not only after `install`,
//! `restore` or `upgrade`:
//! the verb is hard to
//!           find (options may come before it),
//! a zero exit status does not prove anything was provisioned (`mpm
//!           upgrade --all` exits 0 when some managers fail),
//! and the prune is idempotent.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // shim.ts
//! export function runShim(args: string[]): number {
//!   const real = findInPath('mpm', process.env.PATH ?? '', ownPath);
//!   const result = spawnSync(real, args, { stdio: 'inherit' });
//!   pruneStaleOwnCrates(cargoHome());
//!   return result.status ?? 128 + signalNumber(result.signal);
//! }
//! ```

/// Imports the process-environment module (PATH,
/// CARGO_HOME,
/// HOME).
/// `env::var_os` is the reader that answers a variable as operating-system text,
/// so a value that is not valid UTF-8 is still a value (issue 6803).
use std::env;

/// Imports the owned operating-system text type:
/// arguments may be invalid UTF-8,
/// and the shim passes them byte for byte;
/// `PATH` is held in it for the same reason,
/// whose borrowed sibling is `OsStr` and whose text-only cousin is `String`.
use std::ffi::OsString;

/// Imports the file-system module (resolves the shadow's own path).
use std::fs;

/// What:
/// `use std::os::unix::process::ExitStatusExt;` imports a trait that adds `.signal()` to a process's exit
///           status.
/// Why:
/// A child killed by a signal has no exit code,
/// and the shim reports it the way a shell does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node reports `result.signal` directly.
/// ```
use std::os::unix::process::ExitStatusExt;

/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `Child` (a started program that can be waited for),
/// `Command` (build and start a program) and `ExitStatus` (how a finished program ended).
use std::process::{
    Child,
    Command,
    ExitStatus,
};

/// Imports `cargo_home` from `crate::cargo_home`.
use crate::cargo_home::cargo_home;
/// Imports the cleanup text and the variable that asks for the per-path list.
use crate::cleanup_report::{
    VERBOSE_ENV,
    cleanup_lines,
};
/// Imports `EXEC_FAILED_EXIT_CODE`,
/// `NOT_FOUND_EXIT_CODE`,
/// `SHADOWED_NAME`,
/// `SIGNAL_EXIT_CODE_OFFSET` from `crate::constants`.
use crate::constants::{
    EXEC_FAILED_EXIT_CODE,
    NOT_FOUND_EXIT_CODE,
    SHADOWED_NAME,
    SIGNAL_EXIT_CODE_OFFSET,
};
/// Imports the depth guard.
use crate::nesting::{
    NESTING_ENV,
    must_refuse,
    nesting_depth,
};
/// Imports `prune_stale_own_crates` from `crate::prune`.
use crate::prune::prune_stale_own_crates_reporting;
/// Imports the PATH lookup's answer:
/// the program to start and every `mpm` it saw.
use crate::real_binary::Lookup;
/// Imports `find_in_path` from `crate::real_binary`.
use crate::real_binary::lookup_in_path;
/// Imports the arrival marker rules and the check made on the open program just before its start.
use crate::shadow_identity::{
    ARRIVAL_EXIT_CODE,
    StartMode,
    ArrivalStop,
    VetRefusal,
    Vetted,
    arrival_at_this_process,
    arrival_handed_on_at_its_cap,
    arrival_line,
    arrival_stop,
    mark_start,
    vet,
};
/// Imports what this module uses from `crate::shadow_notice`.
/// Imports the notice that follows the tool's version and help.
use crate::shadow_notice::{
    TopLevelRequest,
    help_section,
    top_level_request,
    version_line,
};
/// Imports the messages for a start that did not happen,
/// the two reasons one does not happen,
/// and the message for a PATH that holds no real `mpm`.
use crate::start_failure::{
    StartFailure,
    StartRefusal,
    command_line,
    describe_missing_real_mpm,
    describe_nesting_refusal,
    describe_start_failure,
};
/// Imports the retrying start,
/// the two causes it tells apart,
/// and the line it reports a start that a later try started.
use crate::start_retry::{
    RefusalCause,
    RetryReport,
    StartAttempt,
    retry_line,
    retry_refused_start,
};
/// Imports the environment view and the toolchain roots (where `install` records version-keyed installs).
use crate::toolchain::scope::{
    EnvMap,
    toolchain_roots,
};

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// `pub fn exit_code_of(status: ExitStatus) -> i32` declares a public function turning a finished child's
///           status into the number the shim exits with.
/// Why:
/// A normal exit passes its code through;
/// death by signal becomes `128 + signal`,
/// the shell convention.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function exitCodeOf(result: SpawnSyncReturns): number { return result.status ?? 128 + os.constants.signals[result.signal]; }
/// ```
pub fn exit_code_of(status: ExitStatus) -> i32 {
    // `status.code()` returns `Some(code)` for a normal exit and `None` after a signal; `if let Some(code)` unwraps it.
    if let Some(code) = status.code() {
        return code;
    }
    if let Some(signal) = status.signal() {
        return SIGNAL_EXIT_CODE_OFFSET + signal;
    }
    return EXEC_FAILED_EXIT_CODE;
}

/// What:
/// `pub fn run_program(program: &Path, arguments: &[OsString]) -> std::io::Result<i32>` declares a public
///           function returning a `Result`:
/// `Ok(code)` when the program ran to the end,
/// `Err(error)` when it could not
///           be started.
/// Why:
/// The caller prunes only when the program really ran,
/// and reports a start failure with the right exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runProgram(program: string, args: string[]): number  // throws when the spawn fails
/// ```
pub fn run_program(
    program: &Path,
    arguments: &[OsString],
) -> std::io::Result<i32> {
    return match start_and_wait(program, arguments, 0) {
        ProgramRun::Finished {
            code,
            ..
        } => Ok(code),
        ProgramRun::NotStarted {
            refusal,
            ..
        } => Err(refusal.into_error()),
        ProgramRun::WaitFailed {
            error,
        } => Err(error),
    };
}

/// What:
/// How a start-and-wait ended:
/// the program ran to the end (with its exit code,
/// and how often the system refused the start first),
/// it could not be started (with why,
/// and the retries made),
/// or it started but waiting for it failed.
/// Why:
/// The three need different messages,
/// and only the second means nothing of the command ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProgramRun = { kind: 'finished'; code: number; retry: RetryReport } | { kind: 'not-started'; refusal: StartRefusal; retry: RetryReport } | { kind: 'wait-failed'; error: Error };
/// ```
#[derive(Debug)]
pub enum ProgramRun {
    /// The program ran and ended.
    Finished {
        /// Its exit code (`128 + signal` after a signal).
        code: i32,
        /// What the retrying of the start did.
        retry: RetryReport,
    },
    /// The program could not be started.
    NotStarted {
        /// Why.
        refusal: StartRefusal,
        /// What the retrying of the start did before giving up.
        retry: RetryReport,
    },
    /// The program started but waiting for it failed.
    WaitFailed {
        /// Why.
        error: std::io::Error,
    },
}

/// One spawn of the vetted program with its arguments and nesting depth,
/// which the start retry repeats while the system refuses to create a process.
struct VettedSpawn<'start> {
    /// The program that was checked while open.
    vetted: &'start Vetted,
    /// The arguments the program is started with.
    arguments: &'start [OsString],
    /// How many shadows deep the child starts.
    child_depth: u32,
}

/// Lets the start retry try the spawn again after a refusal.
impl StartAttempt<Child> for VettedSpawn<'_> {
    /// Spawns the vetted program once.
    fn attempt(&mut self) -> std::io::Result<Child> {
        let mut command: Command = self.vetted.command();
        command
            .args(self.arguments)
            .env(NESTING_ENV, self.child_depth.to_string());
        mark_start(&mut command, StartMode::Spawn, SHADOWED_NAME);
        return command.spawn();
    }
}

/// What:
/// Starts `program` with the standard streams inherited and `NESTING_ENV` set to `child_depth`,
/// starting again with growing pauses (within a bound) when the system refuses for lack of processes,
/// then waits for it.
/// Why:
/// A host at its process limit usually recovers within moments;
/// the child needs its depth so a chain of shadows can be stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function startAndWait(program: string, args: Buffer[], childDepth: number): ProgramRun
/// ```
pub fn start_and_wait(
    program: &Path,
    arguments: &[OsString],
    child_depth: u32,
) -> ProgramRun {
    // The program is checked while open and started through that file, under the name the caller used,
    // and the child carries the arrival marker (`shadow_identity.rs`).
    let vetted: Vetted = match vet(program, std::ffi::OsStr::new(SHADOWED_NAME)) {
        Ok(checked) => checked,
        // What:     The system's own error is handed on with its kind, so the message is chosen by what happened.
        // Why:      A program that is no longer there has to reach the missing-program arm: wrapped in a
        //           text it reached the catch-all, which told the reader to run the missing program by hand.
        Err(VetRefusal::NotOpened {
            error,
        }) => {
            return ProgramRun::NotStarted {
                refusal: StartRefusal::System {
                    error,
                },
                retry: RetryReport::default(),
            };
        }
        // What:     A shadow (or a launcher that leads to one) found at the moment of the start.
        // Why:      Starting it would start a shadow, so the start is reported as refused, and the
        //           refusal keeps its own reason: the message for it is not the one for a program fault.
        Err(VetRefusal::LeadsToShadow {
            sentence,
        }) => {
            return ProgramRun::NotStarted {
                refusal: StartRefusal::Shadow {
                    sentence,
                },
                retry: RetryReport::default(),
            };
        }
    };
    let mut attempt: VettedSpawn<'_> = VettedSpawn {
        vetted: &vetted,
        arguments,
        child_depth,
    };
    let (started, retry) = retry_refused_start(&mut attempt);
    let mut child = match started {
        Ok(child) => child,
        Err(error) => {
            return ProgramRun::NotStarted {
                refusal: StartRefusal::System {
                    error,
                },
                retry,
            };
        }
    };
    if let Some(line) = retry_line(program, RefusalCause::NoProcess, &retry.process_limit) {
        // What: the crate's notice writer says the line about the retries and drops a write the stream refuses.
        // Why: the child is then waited for and its exit code is the shadow's,
        //  so this line is a notice on the way and must not end the run before mpm's own status is known.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // say(retryLine(program, RefusalCause.NoProcess, retry.processLimit)!);
        // ```
        crate::notices::say(&line);
    }
    if let Some(line) = retry_line(program, RefusalCause::FileBusy, &retry.file_busy) {
        // What: the same writer says that a start refused for a busy file started on a later try.
        // Why: the wait is longer than usual and a person is owed the reason, which is not the process limit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // say(retryLine(program, RefusalCause.FileBusy, retry.fileBusy)!);
        // ```
        crate::notices::say(&line);
    }
    return match child.wait() {
        Ok(status) => ProgramRun::Finished {
            code: exit_code_of(status),
            retry,
        },
        Err(error) => ProgramRun::WaitFailed {
            error,
        },
    };
}

/// What:
/// `fn own_real_path() -> PathBuf` declares a private function returning an owned path.
/// Why:
/// The PATH search skips every entry that resolves to this executable.
/// Falls back to an empty path,
/// which
///           matches nothing,
/// if the system cannot say.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ownRealPath(): string { return fs.realpathSync(process.execPath); }
/// ```
fn own_real_path() -> PathBuf {
    if let Ok(executable) = env::current_exe() {
        if let Ok(resolved) = fs::canonicalize(&executable) {
            return resolved;
        }
        return executable;
    }
    return PathBuf::new();
}

/// What:
/// `fn prune_after_run()` declares a private function with no result.
/// Why:
/// It deletes the superseded copies and says on standard error which ones,
/// so a person running mpm sees it;
///           standard output stays exactly mpm's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pruneAfterRun(): void { ... }
/// ```
fn prune_after_run() {
    // `env::var("CARGO_HOME").ok()` turns the `Result` into an `Option`: `Some(text)` when set, `None` when unset.
    let home: Option<PathBuf> = cargo_home(env::var("CARGO_HOME").ok(), env::var("HOME").ok());
    if let Some(directory) = home {
        let roots: Vec<PathBuf> = toolchain_roots(&EnvMap::from_process());
        let report = prune_stale_own_crates_reporting(&directory, &roots);
        let verbose: bool = match env::var(VERBOSE_ENV) {
            Ok(value) => !value.is_empty(),
            Err(_) => false,
        };
        for line in cleanup_lines(&report, &directory, verbose) {
            // What: the crate's notice writer says the cleanup summary lines and drops a write the stream refuses.
            // Why: the mpm command already ran and its exit code is what the shadow returns,
            //  so a stream that refuses the summary must not replace that status.
            crate::notices::say(&line);
        }
    }
}

/// What:
/// `fn print_shadow_notice(request: TopLevelRequest, real_mpm: &Path)` declares a private function that writes
///           the shadow's own line (after `--version`) or section (after `--help`) to standard output.
/// Why:
/// A shadow that prints only mpm's text cannot be told apart from mpm.
/// A standard output that refuses the write is ignored:
/// the real mpm's output already went out,
/// and the writer this notice goes through drops the refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function printShadowNotice(request: 'version' | 'help' | 'other', realMpm: string): void
/// ```
fn print_shadow_notice(
    request: TopLevelRequest,
    real_mpm: &Path,
) {
    let text: String = match request {
        TopLevelRequest::Version => version_line(real_mpm),
        TopLevelRequest::Help => help_section(real_mpm),
        TopLevelRequest::Other => return,
    };
    // The shadow's own line or section goes through the crate's report writer, which drops a write the
    // stream refuses: the real mpm's output already went out, so a full or broken standard output must not
    // end this run.
    crate::notices::report(&text);
}

/// What:
/// `pub fn invoked_as_name(arguments: &[OsString]) -> String` returns the name the program was started under:
/// the last path segment of argv[0],
/// as text,
/// or the empty text when there is no argv[0].
/// Why:
/// `main.rs` picks the mode from this name.
/// A process started with an empty argument list (a raw `execve` with `argc == 0`) has no argv[0],
/// and that exotic start must fall through to the command-line mode instead of panicking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function invokedAsName(args: Buffer[]): string { return path.basename(args[0]?.toString() ?? ''); }
/// ```
pub fn invoked_as_name(arguments: &[OsString]) -> String {
    let Some(argument_zero) = arguments.first() else {
        return String::new();
    };
    if let Some(file_name) = Path::new(argument_zero).file_name() {
        return file_name.to_string_lossy().to_string();
    }
    return String::new();
}

/// What:
/// `pub fn run_shim(arguments: Vec<OsString>) -> i32` declares a public function taking the arguments mpm was
///           started with (an owned list) and returning the exit code.
/// Why:
/// `main.rs` calls it when the binary was started under the name `mpm`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runShim(args: Buffer[]): number
/// ```
pub fn run_shim(arguments: Vec<OsString>) -> i32 {
    // The arrival stop comes before anything else: a shadow that a shadow started as its real mpm does nothing and says so in one line
    // (`shadow_identity.rs`), unless a script of the family handed it another tool's name. The nesting count below keeps its say.
    if let Some(arrival) = arrival_at_this_process()
        && let Some(stop) = arrival_stop(&arrival, SHADOWED_NAME)
    {
        crate::notices::say(&arrival_line(SHADOWED_NAME, &arrival, stop));
        return ARRIVAL_EXIT_CODE;
    }
    // The same marker, handed on through a program this shadow's chain started: an `mpm` script that runs this shadow as a
    // child of its own is a process the marker does not name, so the count is what ends the ring it makes.
    if let Some(handed_on) = arrival_handed_on_at_its_cap() {
        crate::notices::say(&arrival_line(SHADOWED_NAME, &handed_on, ArrivalStop::TooManyHopsThroughAnotherProcess));
        return ARRIVAL_EXIT_CODE;
    }
    // What:     `env::var_os("PATH")` reads PATH as operating-system text (an `OsString`) and answers
    //           `Option`: `Some(value)` when the variable is there, whatever its bytes, and `None` when it is not
    //           there at all.
    // Why:      `env::var` refuses a value that is not valid UTF-8 and answers the same error a missing variable
    //           gives, so it cannot tell the two apart, and one entry whose bytes are not text made the whole list
    //           read as empty while the real mpm stood behind it (issue 6803).
    // Gotcha:   `Some("")` and `None` are different states: an empty value is one empty entry, while `None` is no
    //           list at all, and the line below says which one a person is looking at.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pathVariable: Buffer | undefined = process.env.PATH === undefined ? undefined : Buffer.from(process.env.PATH);
    // ```
    let path_variable: Option<OsString> = env::var_os("PATH");
    let own_path: PathBuf = own_real_path();

    // What:     `match &path_variable { Some(value) => ..., None => ... }` picks the branch for a PATH that is there
    //           and one that is not; `Lookup::default()` is the lookup's own empty answer, which is what a lookup on
    //           no list would have produced.
    // Why:      With no PATH there is no list of directories to walk, and the line below still has to name what was
    //           found and what to do about it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lookup = pathVariable === undefined ? emptyLookup : lookupInPath(SHADOWED_NAME, pathVariable, ownPath);
    // ```
    let lookup: Lookup = match &path_variable {
        Some(value) => lookup_in_path(SHADOWED_NAME, value, &own_path),
        None => Lookup::default(),
    };
    let program: PathBuf = match &lookup.chosen {
        Some(found) => found.clone(),
        None => {
            // What:     The whole message, the cause and the remedy, is one text built where the words live; the
            //           last input says whether `PATH` was there to look on at all.
            // Why:      A person who sees only one line and no remedy has to guess whether mpm is missing or out of
            //           order on PATH, and a PATH that was never read is a third state they have to be told apart.
            crate::notices::say(&describe_missing_real_mpm(&lookup, path_variable.is_some()));
            return NOT_FOUND_EXIT_CODE;
        }
    };

    let depth: u32 = nesting_depth(env::var(NESTING_ENV).ok().as_deref());
    if must_refuse(depth) {
        crate::notices::say(&describe_nesting_refusal(
            &arguments,
            &program,
            depth,
            &lookup,
        ));
        return EXEC_FAILED_EXIT_CODE;
    }

    let request: TopLevelRequest = top_level_request(&arguments);
    match start_and_wait(&program, &arguments, depth + 1) {
        ProgramRun::Finished {
            code,
            ..
        } => {
            // Like hub after git's version, but only after a successful plain `--version` or `--help` of mpm itself.
            if code == 0 {
                print_shadow_notice(request, &program);
            }
            prune_after_run();
            return code;
        }
        ProgramRun::NotStarted {
            refusal,
            retry,
        } => {
            let failure = StartFailure {
                outer: &arguments,
                program: &program,
                refusal: &refusal,
                retry,
                depth,
                lookup: &lookup,
            };
            crate::notices::say(&describe_start_failure(&failure));
            return EXEC_FAILED_EXIT_CODE;
        }
        ProgramRun::WaitFailed {
            error,
        } => {
            crate::notices::say(&format!(
                "mpm-shadow: started {} for `{}` but waiting for it failed ({error}); whether the command finished is unknown, and the post-run cleanup did not run",
                shown_in_a_sentence(&program),
                command_line(&arguments)
            ));
            return EXEC_FAILED_EXIT_CODE;
        }
    }
}
