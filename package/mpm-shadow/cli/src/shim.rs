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

/// The start of the program and the wait for it,
/// the retry of a refused start,
/// and the exit code a finished child gives the shadow.
mod the_start_and_its_wait;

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

/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `cargo_home` from `crate::cargo_home`.
use crate::cargo_home::cargo_home;
/// Imports the cleanup text and the variable that asks for the per-path list.
use crate::cleanup_report::{
    VERBOSE_ENV,
    cleanup_lines,
};
/// Imports `EXEC_FAILED_EXIT_CODE`,
/// `NOT_FOUND_EXIT_CODE`
/// and `SHADOWED_NAME` from `crate::constants`.
use crate::constants::{
    EXEC_FAILED_EXIT_CODE,
    NOT_FOUND_EXIT_CODE,
    SHADOWED_NAME,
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
    ArrivalStop,
    arrival_at_this_process,
    arrival_handed_on_at_its_cap,
    arrival_line,
    arrival_stop,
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
    command_line,
    describe_missing_real_mpm,
    describe_nesting_refusal,
    describe_start_failure,
};
/// Imports the environment view and the toolchain roots (where `install` records version-keyed installs).
use crate::toolchain::scope::{
    EnvMap,
    toolchain_roots,
};

/// Re-exports the start of the program and the wait for it,
/// so a caller keeps importing them from `shim`.
pub use self::the_start_and_its_wait::{
    ProgramRun,
    exit_code_of,
    run_program,
    start_and_wait,
};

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
        crate::notices::say(&arrival_line(
            SHADOWED_NAME,
            &handed_on,
            ArrivalStop::TooManyHopsThroughAnotherProcess,
        ));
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
            // What:     The whole message, the cause and the remedy, is built where the words live and handed over
            //           as one part per line; the last input says whether `PATH` was there to look on at all.
            // Why:      A person who sees only one line and no remedy has to guess whether mpm is missing or out of
            //           order on PATH, and a PATH that was never read is a third state they have to be told apart.
            crate::notices::say_lines(&describe_missing_real_mpm(
                &lookup,
                path_variable.is_some(),
            ));
            return NOT_FOUND_EXIT_CODE;
        }
    };

    let depth: u32 = nesting_depth(env::var(NESTING_ENV).ok().as_deref());
    if must_refuse(depth) {
        crate::notices::say_lines(&describe_nesting_refusal(
            &arguments, &program, depth, &lookup,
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
            crate::notices::say_lines(&describe_start_failure(&failure));
            return EXEC_FAILED_EXIT_CODE;
        }
        ProgramRun::WaitFailed {
            error,
        } => {
            crate::notices::say(&format!(
                "mpm-shadow: started {} for `{}` but waiting for it failed ({error}); whether the command finished is unknown, and the post-run cleanup did not run",
                crate::a_path_in_a_printed_line::shown_in_a_sentence(&program),
                command_line(&arguments)
            ));
            return EXEC_FAILED_EXIT_CODE;
        }
    }
}
