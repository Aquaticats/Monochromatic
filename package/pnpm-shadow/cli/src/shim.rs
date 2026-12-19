//! What:
//! The shadow mode:
//! when the binary is started as `pnpm`,
//! it warns about manifest problems in the workspace of the working directory selected by pnpm,
//! finds the real `pnpm` on PATH,
//! runs it as a child with the arguments untouched,
//! waits for it,
//! and exits with the child's own status.
//! Why:
//! The warning never blocks.
//! A scan problem,
//! a missing workspace and a closed standard error all lead to the same thing:
//! pnpm runs.
//! Only a missing or unstartable pnpm is the shadow's own failure.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // shim.ts
//! export function runShim(args: string[]): number {
//!   warnAboutWorkspace();
//!   const real = findInPath('pnpm', process.env.PATH === undefined ? undefined : Buffer.from(process.env.PATH), ownPath);
//!   const result = spawnSync(real, args, { stdio: 'inherit' });
//!   return result.status ?? 128 + signalNumber(result.signal);
//! }
//! ```

/// Imports the process-environment module (PATH,
/// the current directory).
use std::env;

/// Imports the owned operating-system text type:
/// arguments may be invalid UTF-8 and pass byte for byte.
use std::ffi::{
    OsStr,
    OsString,
};

/// Imports the file-system module (resolves the shadow's own path).
use std::fs;

/// Imports `Write`,
/// the trait that adds `write_all` to standard error.
use std::io::Write;

/// What:
/// `use std::os::unix::process::ExitStatusExt;` imports a trait that adds `.signal()` to a process's exit status.
/// Why:
/// A child killed by a signal has no exit code,
/// and the shadow reports it the way a shell does.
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

/// Imports `Command` (build and start a program) and `ExitStatus` (how a finished program ended).
use std::process::{
    Command,
    ExitStatus,
};

/// What:
/// `mod starting_without_a_shell;` declares the start that replaces this shadow with the program,
/// whose code is in `src/shim/starting_without_a_shell.rs`.
/// Why:
/// The call that keeps the kernel's own `ENOEXEC` answer (issue 6759),
/// and the three lists it reads,
/// are a question of their own beside when a start happens,
/// so they stand in one file that this one imports from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { execThroughTheKernel } from './shim/starting_without_a_shell';
/// ```
mod starting_without_a_shell;

/// Imports the start that replaces this process with the program that was checked.
use self::starting_without_a_shell::exec_through_the_kernel;

/// Imports the fixed values.
use crate::constants::{
    EXEC_FAILED_EXIT_CODE,
    NOT_FOUND_EXIT_CODE,
    SHADOWED_NAME,
    SIGNAL_EXIT_CODE_OFFSET,
    STORE_DIRECTORY_VARIABLE,
};
/// Imports the loop guard.
use crate::guard::{
    GUARD_VARIABLE,
    Guard,
    GuardKind,
    MAX_HOPS,
    format_guard,
    is_meant_for,
    parse_guard,
};
/// Imports the list of entries the lookup passed over.
use crate::lookup_skip::PassedOver;
/// Imports the notice handshake.
use crate::notice_marker::{
    claim_marker_in,
    leave_marker_in,
    runtime_dir,
};
/// Imports the words printed for each of those entries.
use crate::passed_over_line::passed_over_line;
/// Imports the PATH lookup and the answer it gives.
use crate::real_binary::{
    Lookup,
    find_in_path,
};
/// Imports the shape a failed start carries,
/// the call that builds the three parts from it,
/// and the sentence builder the exec site uses for the check's own refusal.
/// Why:
/// The spawn site answers a `StartRefusal` and the exec site has already taken it apart,
/// so both name the same two builders and neither prints a text chosen by anything else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StartRefusal, describeStartRefusal, describeRefusedStart, describeFailedStart } from './refused_start';
/// ```
use crate::refused_start::{
    StartRefusal,
    describe_refused_start,
    describe_start_refusal,
    the_exit_status_part,
};
/// Imports the report renderer.
use crate::report::render_report;
/// Imports the workspace scan.
use crate::scan::{
    find_workspace_root,
    scan_workspace,
    store_directory_of_workspace,
};
/// Imports the arrival and vetting rules a start goes through.
use crate::shadow_identity::{
    ARRIVAL_EXIT_CODE,
    ArrivalStop,
    StartMode,
    Vetted,
    arrival_at_this_process,
    arrival_handed_on_at_its_cap,
    arrival_line,
    arrival_stop,
    mark_start,
    vet,
};
/// Imports the notice that follows pnpm's version and help.
use crate::shadow_notice::{
    TopLevelRequest,
    notice_text,
    top_level_request,
};
/// Imports the rule selecting the directory from which this command's workspace is found.
use crate::verb::{
    warning_start,
    workspace_start,
};

/// What:
/// `pub fn exit_code_of(status: ExitStatus) -> i32` turns a finished child's status into the number the shadow exits with.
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
    // `status.code()` is `Some(code)` for a normal exit and `None` after a signal.
    if let Some(code) = status.code() {
        return code;
    }
    if let Some(signal) = status.signal() {
        return SIGNAL_EXIT_CODE_OFFSET + signal;
    }
    return EXEC_FAILED_EXIT_CODE;
}

/// What:
/// `pub fn run_program(program: &Path, arguments: &[OsString], guard_value: Option<&str>, store_directory: Option<&Path>) -> Result<i32, StartRefusal>`
/// returns `Ok(code)` when the program ran to the end,
/// `Err(StartRefusal::RefusedByTheCheck(..))` when the check refused it,
/// and `Err(StartRefusal::RefusedByTheSystem(error))` when the system refused the start.
/// Why:
/// The caller reports a start failure with the right exit code and the sentences its own state needs:
/// the two shapes are a value on the way,
/// so a shadow's refusal is never read as a system answer,
/// and a system error keeps its kind for the sentence that is chosen by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runProgram(program: string, args: string[], guard?: string): number  // throws StartRefusal when the start did not happen
/// ```
pub fn run_program(
    program: &Path,
    arguments: &[OsString],
    guard_value: Option<&str>,
    store_directory: Option<&Path>,
) -> Result<i32, StartRefusal> {
    // `Command::new(program).args(arguments)` builds the command; the guard, when there is one, is added to its environment
    // only (this process's own environment is untouched). `.status()` starts it with the standard streams inherited from
    // this process and waits for it; `?` leaves the function with the `Err` when the start failed.
    // The program is checked while open and started through that file, under the name the caller used,
    // and the child carries the arrival marker (`shadow_identity.rs`).
    // What:     The check answers one of two things (the system could not open the program, or the program is or leads to a
    //           shadow), and both leave this function as the refusal shape a caller prints by.
    // Why:      The caller prints three parts for the check's own state, and a shadow's sentence is no system answer.
    let vetted: Vetted = match vet(program, OsStr::new(SHADOWED_NAME)) {
        // What:     `Ok(checked)` takes the program the check handed back.
        // Why:      Nothing was refused, so the start goes ahead.
        Ok(checked) => checked,
        // What:     `Err(refusal)` leaves this function with that refusal in the shape the caller prints by.
        // Why:      The check's answer names the state it found and what a person does about it.
        Err(refusal) => {
            return Err(StartRefusal::RefusedByTheCheck {
                refusal,
            });
        }
    };
    let mut command: Command = vetted.command();
    command.args(arguments);
    if let Some(value) = guard_value {
        command.env(GUARD_VARIABLE, value);
    }
    if let Some(directory) = store_directory {
        command.env(STORE_DIRECTORY_VARIABLE, directory.as_os_str());
    }
    mark_start(&mut command, StartMode::Spawn, SHADOWED_NAME);
    // What:     `command.status()` starts the child and waits for it, and the `match` turns a start the system refused
    //           into the other shape of `StartRefusal`.
    // Why:      A start that never happened has no code, and the system's error keeps its kind for the sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let status: ExitStatus;
    // try { status = command.status(); } catch (error) { return Err({ kind: 'the system refused', error }); }
    // ```
    let status: ExitStatus = match command.status() {
        Ok(finished) => finished,
        Err(error) => {
            return Err(StartRefusal::RefusedByTheSystem {
                error,
            });
        }
    };
    return Ok(exit_code_of(status));
}

/// What:
/// `fn own_real_path() -> PathBuf` is the shadow's own resolved executable path,
/// or an empty path when the system cannot say.
/// Why:
/// The PATH search skips every entry that resolves to it;
/// an empty path matches nothing.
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
/// `pub fn warn_about_workspace(start: &Path, sink: &mut dyn Write)` scans the workspace that contains `start` and
/// writes the report to `sink` when there is one.
/// Why:
/// The sink is a parameter so tests read the text;
/// the shadow passes standard error.
/// `&mut dyn Write` is a borrowed writer of any type (a TS `Writable`).
/// A write error is ignored on purpose:
/// a closed standard error must not stop pnpm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function warnAboutWorkspace(start: string, sink: Writable): void
/// ```
pub fn warn_about_workspace(
    start: &Path,
    sink: &mut dyn Write,
) {
    // No `pnpm-workspace.yaml` above `start` means there is no workspace to check; pnpm runs without a word.
    let root: PathBuf = match find_workspace_root(start) {
        Some(found) => found,
        None => return,
    };
    let report = scan_workspace(&root);
    if let Some(text) = render_report(&root, &report) {
        // `let _ =` discards the write result on purpose.
        let _ = sink.write_all(text.as_bytes());
    }
}

/// The paths as display text separated by `, `,
/// for the message that names every shadow the lookup skipped.
fn joined_display(paths: &[PathBuf]) -> String {
    let mut texts: Vec<String> = Vec::with_capacity(paths.len());
    for path in paths {
        texts.push(path.display().to_string());
    }
    return texts.join(", ");
}

/// What:
/// `pub fn run_shim(arguments: Vec<OsString>) -> i32` takes the arguments pnpm was started with (an owned list) and
/// returns the exit code.
/// Why:
/// `main.rs` calls it when the binary was started under the name `pnpm`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runShim(args: Buffer[]): number
/// ```
pub fn run_shim(arguments: Vec<OsString>) -> i32 {
    // The arrival stop comes before anything else: a shadow that a shadow started as its real pnpm does nothing and says so in one line
    // (`shadow_identity.rs`), unless a script of the family handed it another tool's name. The loop guard below keeps its say.
    if let Some(arrival) = arrival_at_this_process()
        && let Some(stop) = arrival_stop(&arrival, SHADOWED_NAME)
    {
        eprintln!("{}", arrival_line(SHADOWED_NAME, &arrival, stop));
        return ARRIVAL_EXIT_CODE;
    }
    // The same marker, handed on through a program this shadow's chain started: a `pnpm` script that runs this shadow as a
    // child of its own is a process the marker does not name, so the count is what ends the ring it makes.
    if let Some(arrival) = arrival_handed_on_at_its_cap() {
        eprintln!(
            "{}",
            arrival_line(
                SHADOWED_NAME,
                &arrival,
                ArrivalStop::TooManyHopsThroughAnotherProcess
            )
        );
        return ARRIVAL_EXIT_CODE;
    }
    // The loop guard (`guard.rs`): a value an earlier shadow instance left for the process its candidate started. It counts
    // only when it was left for this very process, so a script that the real pnpm runs never inherits it.
    let mut skipped: Vec<PathBuf> = Vec::new();
    let mut hops: u32 = 0;
    // The process id of the shadow instance that started this one as a child, when there is one (a spawn guard).
    let mut outer_pid: Option<u32> = None;
    if let Ok(text) = env::var(GUARD_VARIABLE)
        && let Some(guard) = parse_guard(&text)
        && is_meant_for(
            &guard,
            std::process::id(),
            std::os::unix::process::parent_id(),
        )
    {
        if guard.kind == GuardKind::Spawn {
            outer_pid = Some(guard.pid);
        }
        skipped = guard.skipped;
        hops = guard.hops;
    }
    if hops >= MAX_HOPS {
        eprintln!(
            "pnpm-shadow: stopped after {hops} hops: the {SHADOWED_NAME} found on PATH keeps leading back to this shadow (tried {})",
            joined_display(&skipped)
        );
        // What:     The sentence every refused start prints as its third part, from the same function, so the number
        //           the cap returns is explained where a person meets it.
        // Why:      The cap ends a run with `EXEC_FAILED_EXIT_CODE` and used to print the bare line above, which left a
        //           person who saw `126` to look the number up (finding L-3 of the second read of 0.1.3-alpha.7).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.stderr.write(theExitStatusPart() + '\n');
        // ```
        eprintln!("{}", the_exit_status_part());
        return EXEC_FAILED_EXIT_CODE;
    }

    // Only the first shadow checks the workspace. pnpm receives the caller's working directory and all original
    // arguments, so a relative `--dir` reaches it exactly once, including when the option follows the command.
    if hops == 0
        && let Some(start) = warning_start(&arguments)
    {
        warn_about_workspace(&start, &mut std::io::stderr());
    }

    // What:     `env::var_os("PATH")` reads the PATH variable as operating-system text (an `OsString`, whose
    // borrowed sibling is `OsStr` and whose text-only cousin is `String`) and answers `Option`: `Some(value)` when
    // the variable is there, whatever its bytes, and `None` when it is not there at all.
    // Why:      `env::var` refuses a value that is not valid UTF-8 and answers the same error a missing variable gives,
    // so it cannot tell the two apart and reads a list that is not text as an empty list (issue 6751).
    // Gotcha:   `Some("")` and `None` are different states: an empty value is one empty entry, while `None` is no list
    // at all, and the block below says which one it is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pathVariable: Buffer | undefined = process.env.PATH === undefined ? undefined : Buffer.from(process.env.PATH);
    // ```
    let path_variable: Option<OsString> = env::var_os("PATH");
    // What:     `own_real_path()` is this shadow's own resolved program, and `skipped` holds the paths an earlier
    // start in the same chain already picked (`guard.rs`); the lookup passes over both and names only the second.
    // Why:      The shadow's own link on `PATH` is what started it and must stay, while a program that leads back to
    // the shadow under another name is an entry the person can remove.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const own = ownRealPath();
    // const skipList = [...skipped];
    // ```
    let own: PathBuf = own_real_path();
    // What:     `let mut found: Option<PathBuf> = None;` starts the answer as the absent case (`None`, the sibling of
    // `Some`); the `if let Some(value) = &path_variable` block below replaces it when the variable is there, and
    // `value.as_os_str()` lends the owned value in the borrowed form the lookup reads.
    // Why:      With no PATH there is no list of folders to search, and the shadow keeps no default path of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let found: string | undefined = undefined;
    // if (pathVariable !== undefined) found = findInPath('pnpm', pathVariable, skipList);
    // ```
    let mut found: Option<PathBuf> = None;
    // What:     `Vec::new()` starts an empty list of the entries the lookup passed over, and the block below replaces
    // it with the list the lookup answered.
    // Why:      With no `PATH` at all the lookup never runs, so the list stays empty and the line about the missing
    // variable stands alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let passedOver: PassedOver[] = [];
    // ```
    let mut passed_over: Vec<PassedOver> = Vec::new();
    if let Some(value) = &path_variable {
        // What:     `find_in_path(...)` answers a `Lookup`: the program it found, or nothing, and every entry it
        // passed over with the reason for each.
        // Why:      Both halves of that answer are needed below: one decides whether the shadow runs pnpm at all, and
        // the other is what the person reads when it does not.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lookup: Lookup = findInPath(SHADOWED_NAME, value, skipList);
        // ```
        let lookup: Lookup = find_in_path(SHADOWED_NAME, value, &own, &skipped);
        found = lookup.found;
        passed_over = lookup.passed_over;
    }
    // What:     `if found.is_none()` runs for a lookup that answered the absent case; the `if path_variable.is_none()`
    // inside chooses between the two states that produce it.
    // Why:      A person whose search found nothing has to be told which state they are in: no `PATH` at all, or a
    // `PATH` that was read and holds no real pnpm.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (found === undefined) {
    //   if (pathVariable === undefined) console.error('PATH is not set ...');
    //   else console.error('no real pnpm found on PATH');
    //   return 127;
    // }
    // ```
    if found.is_none() {
        if path_variable.is_none() {
            eprintln!(
                "pnpm-shadow: PATH is not set, so there is no list of folders to look for the real `{SHADOWED_NAME}` on. The shadow keeps no default path of its own; set PATH and run the command again."
            );
        } else {
            eprintln!("pnpm-shadow: no real {SHADOWED_NAME} found on PATH");
            // What:     `passed_over_line(&passed_over, SHADOWED_NAME)` is the whole block about the entries the
            // lookup passed over: one opening line and one line per entry, each naming the path and what to do about
            // it, or an empty text when nothing was passed over.
            // Why:      The line above alone left the person with nothing to remove or repair, because a dangling
            // link, a folder and a file with no execute bit all produced it (issue 6754).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const block: string = passedOverLine(passedOver, SHADOWED_NAME);
            // ```
            let block: String = passed_over_line(&passed_over, SHADOWED_NAME);
            if !block.is_empty() {
                // What:     `eprint!` writes the block to standard error without adding anything of its own; the block
                // already ends each of its lines with a newline.
                // Why:      Standard output stays pnpm's own, and the block follows the line it belongs to.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // process.stderr.write(block);
                // ```
                eprint!("{block}");
            }
        }
        return NOT_FOUND_EXIT_CODE;
    }
    // What:     `.unwrap_or_default()` takes the path out of `Some`, and substitutes an empty path only in the absent
    // case, which the block above already returned from.
    // Why:      `program` holds the file this run hands over to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program: string = found;
    // ```
    let program: PathBuf = found.unwrap_or_default();
    let request: TopLevelRequest = top_level_request(&arguments);
    // The workspace's `storeDir`, expanded with the canonical home spelling, reaches pnpm through
    // PNPM_CONFIG_STORE_DIR so relative workspace links resolve on a host whose home is a symbolic link.
    let store_directory: Option<PathBuf> = workspace_start(&arguments)
        .as_deref()
        .and_then(store_directory_of_workspace);

    // What:     Two resolved paths join the skip list for the next instance: this shadow's own program and the
    //           candidate it chose. The candidate goes on first, so a launcher or another link that leads back to the
    //           shadow is skipped there; this program goes on second, so a release that reads this list and carries no
    //           identity section (`0.1.1` and `0.1.2`) skips it too (issue 6750).
    // Why:      This program's own path is the one path an older release cannot learn by looking at a file, because a
    //           release before `0.1.3-alpha.1` carries no `.monochromatic_shadow_identity` section. Without that path
    //           on the list, the older release picks this shadow's link again and the start stops on arrival; with it,
    //           the older release passes over the link and finds the real pnpm. The value is bound to this process, so
    //           neither path reaches a program the real pnpm starts.
    let chosen: PathBuf = match fs::canonicalize(&program) {
        Ok(resolved) => resolved,
        Err(_) => program.clone(),
    };
    skipped.push(chosen);
    // What:     `skipped.push(own)` appends this shadow's own resolved program, which `find_in_path` already passed
    //           over in this instance's lookup.
    // Why:      The lookup of a release before `0.1.3-alpha.1` reads this list through `PNPM_SHADOW_GUARD`
    //           (`guard.rs`), whose format those releases parse the same way this one does.
    skipped.push(own);
    let guard_kind: GuardKind = if request == TopLevelRequest::Other {
        GuardKind::Exec
    } else {
        GuardKind::Spawn
    };
    let guard_value: String = format_guard(&Guard {
        kind: guard_kind,
        pid: std::process::id(),
        hops: hops + 1,
        skipped,
    });

    // What:     The program is started through the kernel's own `execve`, which replaces this process with pnpm: same
    //           process id, same standard streams, and the exit status and signals are pnpm's own because nothing of the
    //           shadow is left to report them. The call returns only when it failed, so the value it returns is always an
    //           error.
    // Why:      The shadow adds nothing after a run that needs no notice, so it must not stay resident to wait for pnpm,
    //           and a file the kernel will not start has to be refused here rather than run by a shell (issue 6759).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // execve(program, argv, envp);  // never returns on success; Node has no exec, this is the POSIX call
    // ```
    if request == TopLevelRequest::Other {
        let vetted: Vetted = match vet(&program, OsStr::new(SHADOWED_NAME)) {
            Ok(checked) => checked,
            // What:     `Err(refusal)` is the start check's refusal, printed as the three parts this crate prints for
            //           it, chosen by the refusal's own shape and kind.
            // Why:      The shadow has not replaced itself yet, so it can still say what it found, what to do about it,
            //           and what its exit status means (issue 6755).
            Err(refusal) => {
                eprintln!("{}", describe_refused_start(&program, &refusal));
                return EXEC_FAILED_EXIT_CODE;
            }
        };
        // What:     The command is built for the one thing it still carries at this start site: the environment the
        //           program is given, which is this process's own plus the guard value and the arrival marker.
        // Why:      `execve` takes the words and the environment as bare lists, so the words are handed over on their own
        //           and the environment is read from the command that assembles it (`guard.rs`, `shadow_identity.rs`).
        let mut command: Command = vetted.command();
        command.env(GUARD_VARIABLE, &guard_value);
        if let Some(directory) = &store_directory {
            command.env(STORE_DIRECTORY_VARIABLE, directory.as_os_str());
        }
        mark_start(&mut command, StartMode::Exec, SHADOWED_NAME);
        let error: std::io::Error = exec_through_the_kernel(&vetted, &arguments, &command);
        // What: `describe_start_refusal` builds the three parts from the shape the failure carries, which here is the
        //       system's own answer.
        // Why: this failure is the kernel's own answer, and a `NotFound` here covers a missing interpreter as well as
        // a missing file, which the message has to tell apart (issue 6753); every arm also says what to do and what
        // the exit status means (issue 6755).
        eprintln!(
            "{}",
            describe_start_refusal(
                &program,
                &StartRefusal::RefusedByTheSystem {
                    error,
                },
            )
        );
        return EXEC_FAILED_EXIT_CODE;
    }

    // A version or help request keeps the shadow alive until pnpm finishes, because the notice follows pnpm's text.
    // The notice handshake (`notice_marker.rs`): clear a marker an earlier run with this process id may have left, then
    // after pnpm finishes check whether an instance below this one already printed the notice.
    let own_pid: u32 = std::process::id();
    let runtime: Option<PathBuf> = runtime_dir();
    if let Some(dir) = &runtime {
        let _ = claim_marker_in(dir, own_pid);
    }
    match run_program(
        &program,
        &arguments,
        Some(&guard_value),
        store_directory.as_deref(),
    ) {
        Ok(code) => {
            // Like hub after git's version: only after a successful top-level `--version` or `--help` of pnpm itself,
            // so the notice follows pnpm's own text on standard error and never adds to standard output. A closed
            // standard error is ignored on purpose: pnpm's output already went out. When the candidate was a launcher
            // that started another shadow instance, that inner instance knows which pnpm really ran and printed the
            // notice; this instance then stays silent, and passes the fact on to the instance above it, if there is one.
            if code == 0
                && let Some(text) = notice_text(request, &program)
            {
                let printed_below: bool = match &runtime {
                    Some(dir) => claim_marker_in(dir, own_pid),
                    None => false,
                };
                if !printed_below {
                    let _ = std::io::stderr().write_all(text.as_bytes());
                }
                if let Some(dir) = &runtime
                    && let Some(outer) = outer_pid
                {
                    leave_marker_in(dir, outer);
                }
            }
            return code;
        }
        Err(refusal) => {
            // What: `describe_start_refusal` builds the three parts from the shape `run_program` answered with.
            // Why: `run_program` hands on either the check's refusal or the system's own error, and a `NotFound` in the
            // second covers a missing interpreter as well as a missing file (issue 6753); every arm also says what to
            // do and what the exit status means (issue 6755), and a shadow's refusal is never read as a system answer.
            eprintln!("{}", describe_start_refusal(&program, &refusal));
            return EXEC_FAILED_EXIT_CODE;
        }
    }
}
