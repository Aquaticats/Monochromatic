//! What:
//!  Cargo compile arguments,
//!  one sidecar's compile refusal and every refused sidecar beside a package.
//! Why:
//!  The check runs each sidecar crate's own `cargo check --all-targets --locked --offline`
//!  in that sidecar's directory,
//!  keeps its first refusal line or its status and signal,
//!  and reports one problem per refused sidecar in sidecar-name order.
//!  Captured from `package/git-policy/cli/bin/native-sidecar-compile-check.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { compileRefusal, sidecarCompileProblems } from './native-sidecar-compile-check.ts';
//! ```

/// Import the compile error type and its constructor branches.
/// What:
///     `SidecarCompileError` carries the three refusal kinds of a compile check.
/// Why:
///     The reader returns the exact TypeScript error class name and sentence for each branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SidecarCompileError } from './sidecar_command_compile_error.rs';
/// ```
use crate::sidecar_command_compile_error::SidecarCompileError;
/// Import the problem record and refusal line selector.
/// What:
///     `SidecarCompileProblem` stores one refused sidecar and `compile_refusal_line` reads cargo's line.
/// Why:
///     Every failed compile becomes one typed problem record for the command's report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compileRefusalLine, type SidecarCompileProblem } from './native-sidecar-compile-check.ts';
/// ```
use crate::sidecar_command_compile_problem::{
    SidecarCompileProblem,
    compile_refusal_line,
};
/// Import the shared sidecar directory discovery.
/// What:
///     `sidecar_directories` finds sibling crates with manifests in JavaScript code-unit order.
/// Why:
///     Both sidecar checks discover the same sibling crates beside a package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sidecarDirectories } from './native-sidecar-lock-check.ts';
/// ```
use crate::sidecar_locks_traversal::sidecar_directories;
/// Import the program supervisor's bounded captured run.
/// What:
///     `output_of_within_bound` starts one program,
///     keeps its output in anonymous files and ends it at the duration ceiling.
/// Why:
///     The repository's program control uses this shared supervisor,
///     and a hung compiler never waits forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCommand } from './native-verification-process.ts';
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
/// Import the standard signal numbers for Node-style signal names.
/// What:
///     `Signal` holds the platform's signal constants in rustix,
///     beside `rustix::process::getpid` and `rustix::process::kill_process`.
/// Why:
///     A compile killed by a signal reports the same `SIGTERM` style name the TypeScript output uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.kill / child.signalCode = 'SIGTERM'
/// ```
use rustix::process::Signal;
/// Import process command construction and exit-status reading.
/// What:
///     `Command`,
/// `ExitStatus` and `ExitStatusExt` build the child and read its code or signal.
/// Why:
///     The child runs in the sidecar directory with the exact captured argument array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::os::unix::process::ExitStatusExt;
/// Import path types for the crate directories.
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` an owned one;
/// their siblings are `String` and `&str`.
/// Why:
///     Sidecar discovery returns owned directories and the compile checker runs inside each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // directory: string
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import process construction and exit status types.
/// What:
///     `Command` builds one argument array without a shell and `ExitStatus` carries its ending.
/// Why:
///     Cargo is started directly with no shell interpretation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // spawn(command, args, { capture: true, cwd, allowFailure: true });
/// ```
use std::process::{
    Command,
    ExitStatus,
};
/// Import duration for the compile bound.
/// What:
///     `Duration` is a whole span of time;
/// its siblings are `Instant` and `SystemTime`.
/// Why:
///     The compile ceiling is passed to the supervisor as a duration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // deadlineMilliseconds: 1_800_000
/// ```
use std::time::Duration;

/// What:
///  Milliseconds in one second.
/// Why:
///  The compile bound is written in minutes and converted to milliseconds for its refusal sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MILLISECONDS_PER_SECOND = 1_000;
/// ```
const MILLISECONDS_PER_SECOND: u64 = 1_000;
/// What:
///  Seconds in one minute.
/// Why:
///  The compile bound is written in minutes and converted to milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SECONDS_PER_MINUTE = 60;
/// ```
const SECONDS_PER_MINUTE: u64 = 60;
/// What:
///  Minutes a sidecar's compile may run.
///  `u64` is an unsigned whole number and its siblings are `u32`,
///  `usize`,
///  `i32`.
/// Why:
///  Three times the slower of the two cold compiles measured at 584 s in
///  `doc/troubleshooting/daily-update-times-out-a-rust-check-named-lint-types.md`,
///  so the bound stops a hung compiler instead of leaving a check that never answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MINUTES_A_SIDECAR_COMPILE_MAY_RUN = 30;
/// ```
const MINUTES_A_SIDECAR_COMPILE_MAY_RUN: u64 = 30;
/// What:
///  Longest a sidecar compile may run,
///  in milliseconds.
/// Why:
///  The supervisor ceiling and the deadline refusal sentence share this exact value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const COMPILE_TIMEOUT_MS = MINUTES_A_SIDECAR_COMPILE_MAY_RUN * MILLISECONDS_PER_MINUTE;
/// ```
pub const COMPILE_CHECK_BOUND_MILLISECONDS: u64 =
    MINUTES_A_SIDECAR_COMPILE_MAY_RUN * SECONDS_PER_MINUTE * MILLISECONDS_PER_SECOND;
/// What:
///  The compile ceiling handed to the shared supervisor.
/// Why:
///  One duration derived from `COMPILE_CHECK_BOUND_MILLISECONDS` bounds every sidecar compile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMPILE_TIMEOUT_MS = 1_800_000;
/// ```
const COMPILE_CHECK_BOUND: Duration = Duration::from_millis(COMPILE_CHECK_BOUND_MILLISECONDS);
/// What:
///  The exact Cargo arguments of one sidecar compile.
/// Why:
///  The compile check runs the sidecar's own first `lint.types` command and nothing wider.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const args = ['check', '--all-targets', '--locked', '--offline'];
/// ```
pub const CARGO_CHECK_ARGUMENTS: [&str; 4] = ["check", "--all-targets", "--locked", "--offline"];

/// What:
///  The Node-style signal name of one received signal number.
/// Why:
///  A compile killed by a signal reports `SIGTERM` rather than a bare number in its refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signalNameOf(signal: NodeJS.Signals): string { return signal; }
/// ```
fn signal_name_of(signal_number: i32) -> String {
    let standard_signals: [(&str, Signal); 30] = [
        ("SIGHUP", Signal::HUP),
        ("SIGINT", Signal::INT),
        ("SIGQUIT", Signal::QUIT),
        ("SIGILL", Signal::ILL),
        ("SIGTRAP", Signal::TRAP),
        ("SIGABRT", Signal::ABORT),
        ("SIGBUS", Signal::BUS),
        ("SIGFPE", Signal::FPE),
        ("SIGKILL", Signal::KILL),
        ("SIGUSR1", Signal::USR1),
        ("SIGSEGV", Signal::SEGV),
        ("SIGUSR2", Signal::USR2),
        ("SIGPIPE", Signal::PIPE),
        ("SIGALRM", Signal::ALARM),
        ("SIGTERM", Signal::TERM),
        ("SIGSTKFLT", Signal::STKFLT),
        ("SIGCHLD", Signal::CHILD),
        ("SIGCONT", Signal::CONT),
        ("SIGSTOP", Signal::STOP),
        ("SIGTSTP", Signal::TSTP),
        ("SIGTTIN", Signal::TTIN),
        ("SIGTTOU", Signal::TTOU),
        ("SIGURG", Signal::URG),
        ("SIGXCPU", Signal::XCPU),
        ("SIGXFSZ", Signal::XFSZ),
        ("SIGVTALRM", Signal::VTALARM),
        ("SIGPROF", Signal::PROF),
        ("SIGWINCH", Signal::WINCH),
        ("SIGIO", Signal::IO),
        ("SIGPWR", Signal::POWER),
    ];
    for (name, standard_signal) in standard_signals {
        if standard_signal.as_raw() == signal_number {
            return name.to_string();
        }
    }
    if Signal::SYS.as_raw() == signal_number {
        return "SIGSYS".to_string();
    }
    return format!("SIG{signal_number}");
}

/// What:
///  The status text of a finished compile:
///  its exit code or `none` when a signal ended it.
/// Why:
///  A compile that printed no error line still reports how cargo ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const statusText = String(outcome.status ?? 'none');
/// ```
fn status_text_of(status: &ExitStatus) -> String {
    match status.code() {
        Some(code) => {
            return code.to_string();
        }
        None => {
            return "none".to_string();
        }
    }
}

/// What:
///  The signal text of a finished compile:
///  its Node-style name or `none` when it exited itself.
/// Why:
///  A signal-ended compile names the signal in the same sentence as a silent exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const signalText = outcome.signal ?? 'none';
/// ```
fn signal_text_of(status: &ExitStatus) -> String {
    match status.signal() {
        Some(signal_number) => {
            return signal_name_of(signal_number);
        }
        None => {
            return "none".to_string();
        }
    }
}

/// What:
///  Compile one sidecar through a named Cargo program,
///  returning its refusal or an empty string when it compiled.
/// Why:
///  Tests use a disposable Cargo stand-in without changing the process-wide `PATH`,
///  and the public checker uses `cargo` from the inherited environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function compileRefusal({ directory }: { readonly directory: string }): Promise<string> { ... }
/// ```
pub fn compile_refusal_with_program(
    directory: &Path,
    program: &Path,
) -> Result<String, SidecarCompileError> {
    let mut command: Command = Command::new(program);
    command.args(CARGO_CHECK_ARGUMENTS);
    command.current_dir(directory);
    let output = match output_of_within_bound(&mut command, COMPILE_CHECK_BOUND) {
        Ok(output) => output,
        Err(source) if source.kind() == std::io::ErrorKind::TimedOut => {
            return Err(SidecarCompileError::StoppedAtDeadline {
                milliseconds: COMPILE_CHECK_BOUND_MILLISECONDS,
                source,
            });
        }
        Err(source) => {
            return Err(SidecarCompileError::CargoRunFailed {
                source,
            });
        }
    };
    if output.status.success() {
        return Ok(String::new());
    }
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    let refusal: String = compile_refusal_line(stderr.as_str());
    if !refusal.is_empty() {
        return Ok(refusal);
    }
    return Ok(format!(
        "cargo ended without printing an error line: status {}, signal {}",
        status_text_of(&output.status),
        signal_text_of(&output.status)
    ));
}

/// What:
///  Compile one sidecar through `cargo` selected from the inherited environment.
/// Why:
///  The command keeps the caller's own Cargo selection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await compileRefusal({ directory });
/// ```
pub fn compile_refusal(directory: &Path) -> Result<String, SidecarCompileError> {
    return compile_refusal_with_program(directory, Path::new("cargo"));
}

/// What:
///  Every sidecar beside one package that no longer compiles against it,
///  through a named Cargo program.
/// Why:
///  Tests inspect the typed problem records with a disposable Cargo stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function sidecarCompileProblems({ packageDirectory }: { readonly packageDirectory: string }): Promise<readonly SidecarCompileProblem[]> { ... }
/// ```
pub fn sidecar_compile_problems_with_program(
    package_directory: &Path,
    program: &Path,
) -> Result<Vec<SidecarCompileProblem>, SidecarCompileError> {
    let sidecars: Vec<PathBuf> = sidecar_directories(package_directory)?;
    let mut problems: Vec<SidecarCompileProblem> = Vec::new();
    for directory in sidecars {
        let refusal: String = compile_refusal_with_program(directory.as_path(), program)?;
        if refusal.is_empty() {
            continue;
        }
        let sidecar_name: String = match directory.file_name() {
            Some(name) => name.to_string_lossy().into_owned(),
            None => String::new(),
        };
        problems.push(SidecarCompileProblem {
            sidecar: sidecar_name,
            directory,
            refusal,
        });
    }
    return Ok(problems);
}

/// What:
///  Every sidecar beside one package that no longer compiles against it.
/// Why:
///  The command reports one problem per refused sidecar and exits one when any remains.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await sidecarCompileProblems({ packageDirectory });
/// ```
pub fn sidecar_compile_problems(
    package_directory: &Path
) -> Result<Vec<SidecarCompileProblem>, SidecarCompileError> {
    return sidecar_compile_problems_with_program(package_directory, Path::new("cargo"));
}
