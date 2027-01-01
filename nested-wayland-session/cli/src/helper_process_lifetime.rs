//! Keeping helper processes from outliving the session process.
//!
//! `PR_SET_PDEATHSIG` asks the kernel to end an unconfined child when the process that started it ends,
//!  including when that process is killed with `SIGKILL`,
//!  because the kernel closes every descriptor and ends every thread of a dead process.
//! An `exec` that enters an AppArmor profile clears the parent-death signal
//!  (`doc/troubleshooting/pdeathsig-is-cleared-by-a-confined-exec.md`),
//!  and this host's `at-spi2-registryd` profile is such a transition.
//! A helper that may enter a profile therefore runs under a supervisor process of this binary,
//!  which holds the read end of a pipe whose write end only the session process owns.
//! When the session process ends,
//!  even by `SIGKILL`,
//!  the kernel closes the write end,
//!  the supervisor reads end of file,
//!  kills the helper,
//!  and exits.

/// Imports `OsStr` and `OsString` for an executable path and arguments that need not be UTF-8.
use std::ffi::{
    OsStr,
    OsString,
};

/// Imports file opening for the optional helper standard-error log.
use std::fs::OpenOptions;
/// Imports `Write` so the supervisor flushes the helper's process number.
use std::io::Write;

/// Imports `OwnedFd` (an owned file descriptor,
///  sibling of raw `i32`) and `FromRawFd` to own descriptors returned by the C library.
use std::os::fd::{
    FromRawFd,
    OwnedFd,
};

/// Imports `PermissionsExt` for the Unix mode bits that say a file is executable.
use std::os::unix::fs::PermissionsExt;

/// Imports `CommandExt` for `pre_exec`,
/// the hook that runs in the child between fork and exec.
use std::os::unix::process::CommandExt;

/// Imports `ExitStatusExt` for the signal number of a signal-killed child.
use std::os::unix::process::ExitStatusExt;

/// Imports owned paths for locating the supervisor executable.
use std::path::{
    Path,
    PathBuf,
};

/// Imports process construction and exit statuses.
use std::process::{
    Child,
    Command,
    ExitCode,
    ExitStatus,
    Stdio,
};

/// Imports shared error context and the result channel.
use anyhow::{
    Context,
    Result,
    bail,
};

/// Imports lazy error text for failures that need a formatted message.
use crate::lazy_error_text::with_message;

/// Hidden first argument that enters the supervisor role.
///
/// What:
///      `pub const SUPERVISOR_ARGUMENT: &str = "__supervise_helper_process";`.
/// Why:
///       The session starts the supervisor as a hidden mode of the same binary,
///  before its command-line parser sees arguments,
///  so no second shipped program is needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SUPERVISOR_ARGUMENT = '__supervise_helper_process';
/// ```
pub const SUPERVISOR_ARGUMENT: &str = "__supervise_helper_process";

/// Hidden first argument that enters the session process-tree guard role.
///
/// What:
///      `pub const SESSION_TREE_GUARD_ARGUMENT: &str = "__guard_session_process_tree";`.
/// Why:
///       The guard is a hidden mode of the same shipped binary,
///  so no second shipped program is needed to end the session's process group when the session dies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SESSION_TREE_GUARD_ARGUMENT = '__guard_session_process_tree';
/// ```
pub const SESSION_TREE_GUARD_ARGUMENT: &str = "__guard_session_process_tree";

/// Environment variable naming a file that receives the supervised helper's standard error.
///
/// What:
///      `pub const HELPER_STDERR_FILE_VARIABLE: &str = "__MONOCHROMATIC_HELPER_STDERR_FILE";`.
/// Why:
///       Most helpers discard standard error,
///  but the sandboxed Orca helper needs `bwrap`'s and Orca's error text kept for diagnosis.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HELPER_STDERR_FILE_VARIABLE = '__MONOCHROMATIC_HELPER_STDERR_FILE';
/// ```
pub const HELPER_STDERR_FILE_VARIABLE: &str = "__MONOCHROMATIC_HELPER_STDERR_FILE";

/// Environment variable asking that the supervised helper start with `SIGPIPE` ignored.
///
/// What:
///      `pub const HELPER_IGNORE_BROKEN_PIPE_VARIABLE: &str = "__MONOCHROMATIC_HELPER_IGNORE_BROKEN_PIPE";`.
/// Why:
///       `speech-dispatcher` writes to module pipes before it ignores `SIGPIPE` itself,
///  so a module that already exited kills the server at startup with status 141.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HELPER_IGNORE_BROKEN_PIPE_VARIABLE = '__MONOCHROMATIC_HELPER_IGNORE_BROKEN_PIPE';
/// ```
pub const HELPER_IGNORE_BROKEN_PIPE_VARIABLE: &str = "__MONOCHROMATIC_HELPER_IGNORE_BROKEN_PIPE";

/// Name of the shipped binary that contains the supervisor role.
///
/// What:
///      `const MAIN_BINARY_NAME: &str = "monochromatic-nested-wayland-session";`.
/// Why:
///       A test binary sits in `target/<profile>/deps` while its build's main binary sits one directory above,
///  so searching up from the running executable finds the supervisor in both tests and production.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAIN_BINARY_NAME = 'monochromatic-nested-wayland-session';
/// ```
const MAIN_BINARY_NAME: &str = "monochromatic-nested-wayland-session";

/// How long the supervisor waits for either its helper to exit or its pipe to become readable.
///
/// What:
///      `const SUPERVISOR_POLL_MILLIS: libc::c_int = 25;`.
/// Why:
///       A blocked `poll` with a short timeout lets the loop reap an exited helper without a second thread,
///  and lets it notice a killed parent within a few tens of milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SUPERVISOR_POLL_MILLIS = 25;
/// ```
const SUPERVISOR_POLL_MILLIS: libc::c_int = 25;

/// Answers whether `path` names an executable regular file.
///
/// What:
///      `fn is_executable(path: &Path) -> bool`.
///  True for a regular file with any execute bit set.
/// Why:
///       The standard directories a candidate path is joined in may hold directories,
///  libraries,
///  or nothing at all;
///      only an executable can be started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isExecutable(path: string): boolean {
///   const info = statSync(path); // catch -> false
///   return info.isFile() && (info.mode & 0o111) !== 0;
/// }
/// ```
fn is_executable(path: &Path) -> bool {
    let Ok(metadata) = std::fs::metadata(path) else {
        return false;
    };
    return metadata.is_file() && (metadata.permissions().mode() & 0o111) != 0;
}

/// Finds the executable whose hidden argument starts the supervisor.
///
/// What:
///      `pub(crate) fn supervisor_program() -> Result<PathBuf>`.
///  Walks up from the running executable and returns the first directory holding an
///  executable named `monochromatic-nested-wayland-session`.
/// Why:
///       The production binary finds itself in its own directory;
///  a test binary in `target/<profile>/deps` finds the build's main binary one level above.
///
/// # Errors
///
/// Fails when no such executable is found beside the running executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function supervisorProgram(): string {
///   const current = process.execPath;
///   for (const dir of ancestors(current)) {
///     const candidate = join(dir, MAIN_BINARY_NAME);
///     if (isExecutable(candidate)) return candidate;
///   }
///   throw new Error('could not find the session executable');
/// }
/// ```
pub(crate) fn supervisor_program() -> Result<PathBuf> {
    let current = std::env::current_exe().context("locating the running session executable")?;
    for ancestor in current.ancestors() {
        let candidate = ancestor.join(MAIN_BINARY_NAME);
        if is_executable(&candidate) {
            return Ok(candidate);
        }
    }
    // What:     Under `cfg(test)` the test binary may sit in Cargo's shared build directory while
    //           the crate's main binary sits in the crate's own `target` directory.
    // Why:       Cargo's lean build-dir layout puts test executables under the host cache;
    //  the manifest directory locates the main binary built by the same test command.
    #[cfg(test)]
    for profile in ["debug", "release"] {
        let candidate = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(profile)
            .join(MAIN_BINARY_NAME);
        if is_executable(&candidate) {
            return Ok(candidate);
        }
    }
    // What:     `bail!(...)` returns an error value from the function immediately.
    // Why:      Without a binary that understands the hidden argument there is no supervisor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new Error(`could not find ${MAIN_BINARY_NAME}`);
    // ```
    bail!(
        "could not find the {MAIN_BINARY_NAME} executable beside {} for the helper supervisor",
        current.display(),
    )
}

/// Creates a close-on-exec pipe whose read end goes to the supervisor.
///
/// What:
///      `pub(crate) fn supervision_pipe() -> Result<(OwnedFd, OwnedFd)>`.
///  The first descriptor is the read end the supervisor watches;
///  the second is the write end the session process keeps open.
/// Why:
///       `O_CLOEXEC` keeps either end from leaking into the helper,
///  so only the session process's death closes the write end.
///
/// # Errors
///
/// Fails when the operating system refuses to create the pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function supervisionPipe(): [number, number] {
///   return pipe2(O_CLOEXEC);
/// }
/// ```
pub(crate) fn supervision_pipe() -> Result<(OwnedFd, OwnedFd)> {
    // What:     `[0 as libc::c_int; 2]` is the two-element array `pipe2` writes the two
    //           descriptors into. `as libc::c_int` names the C 32-bit signed integer
    //           (siblings: `i64`, `i32`, `u32`).
    // Why:      The array is zeroed so the call has memory to write its answer into.
    let mut descriptors = [0 as libc::c_int; 2];
    // What:     `unsafe { libc::pipe2(...) }` calls the C library's pipe creator; it is
    //           `unsafe` because the pointer must point to two writable integers and the
    //           call writes into them.
    // Why:      `O_CLOEXEC` sets close-on-exec on both ends atomically, so a helper started
    //           later never keeps the write end open after the session dies.
    let created = unsafe { libc::pipe2(descriptors.as_mut_ptr(), libc::O_CLOEXEC) };
    if created != 0 {
        return Err(std::io::Error::last_os_error())
            .context("creating the helper supervision pipe");
    }
    // What:     `unsafe { OwnedFd::from_raw_fd(...) }` takes ownership of a raw descriptor;
    //           it is `unsafe` because passing the same descriptor to two owners would
    //           close it twice.
    // Why:      `OwnedFd` closes each descriptor when it is dropped.
    let read_end = unsafe { OwnedFd::from_raw_fd(descriptors[0]) };
    let write_end = unsafe { OwnedFd::from_raw_fd(descriptors[1]) };
    return Ok((read_end, write_end));
}

/// Asks the kernel to end `command`'s child when the session process ends.
///
/// What:
///      `pub(crate) fn end_with_the_parent(command: &mut Command)`.
///  Installs `PR_SET_PDEATHSIG` with `SIGKILL` in the forked child before `exec`,
///  and fails the start when the parent already ended before the call.
/// Why:
///       An unconfined helper like `dbus-daemon` then ends with the session even when the
///  session is killed with `SIGKILL`.
/// Gotcha:
///        An AppArmor profile transition clears this signal at `exec`;
///      use the supervisor for helpers whose executable is confined.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endWithTheParent(command: ChildProcess) {
///   const parent = process.pid;
///   command.beforeExec(() => {
///     prctl(PR_SET_PDEATHSIG, SIGKILL);
///     if (getppid() !== parent) throw new Error('parent ended');
///   });
/// }
/// ```
pub(crate) fn end_with_the_parent(command: &mut Command) {
    // What:     `std::process::id() as libc::pid_t` reads this process's number as the C
    //           signed integer type (`pid_t`; siblings: `u32`, `i64`).
    // Why:      The child compares its parent number against this value after setting the
    //           signal, closing the window where the parent dies between fork and `prctl`.
    let session_process = std::process::id() as libc::pid_t;
    // What:     `unsafe { command.pre_exec(...) }` registers a closure that runs in the child
    //           after `fork` and before `exec`.
    // Why:      `pre_exec` is the only standard hook that runs code in the child at that point.
    // Gotcha:
    //           The closure must stay async-signal-safe: only `prctl`, `getppid` and returning
    //           an error are called, no allocation or locking.
    unsafe {
        command.pre_exec(move || {
            // What:     `libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL, 0, 0, 0)` asks the
            //           kernel to send `SIGKILL` to this child when its parent ends.
            // Why:      `SIGKILL` cannot be caught or ignored, so the child cannot outlive the
            //           session by accident.
            let set = libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL, 0, 0, 0);
            if set != 0 {
                return Err(std::io::Error::last_os_error());
            }
            // What:     `libc::getppid() != session_process` compares the live parent number
            //           with the number recorded before the fork.
            // Why:      If the parent already died, the death signal fired before it was set,
            //           so fail the start instead of leaving an orphan helper.
            if libc::getppid() != session_process {
                return Err(std::io::Error::from_raw_os_error(libc::ESRCH));
            }
            // What:     `Ok(())` is the success variant of the `io::Result` the hook returns.
            // Why:      A successful hook lets `exec` run the helper normally.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return;
            // ```
            return Ok(());
        });
    }
}

/// Puts the session and everything it starts in one process group and starts a guard that ends it.
///
/// What:
///      `pub fn keep_process_tree_with_the_session() -> Result<()>`.
///  Moves this process into a new process group led by its own process number,
///  creates a close-on-exec pipe,
///  and starts the same binary in the hidden guard role in a process group of its own,
///  with the pipe's read end as standard input.
///  The write end is leaked so it closes only when the session process dies,
///  even by `SIGKILL`.
/// Why:
///       A parent-death signal reaches only one unconfined child and is cleared by an `exec` into an
///       AppArmor profile;
///  a process group holds every child,
///      grandchild,
///      D-Bus activated helper and hosted program together,
///  and the guard ends the whole group when the session process's write end closes.
///
/// # Errors
///
/// Fails when the process group cannot be created,
/// the pipe cannot be made,
/// or the guard cannot be started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keepProcessTreeWithTheSession(): void {
///   setpgid(0, process.pid);
///   const [readEnd, writeEnd] = pipe2(O_CLOEXEC);
///   spawn(process.execPath, [GUARD_ARGUMENT, String(process.pid)], { stdio: [readEnd, 'ignore', 'ignore'], detached: true });
///   // never close writeEnd until this process exits
/// }
/// ```
pub fn keep_process_tree_with_the_session() -> Result<()> {
    // What:     `libc::getpid()` reads this process's number as `pid_t`.
    // Why:      The new process group's number is this process's number, so it cannot collide with
    //           another live group while this process exists.
    let session_process = unsafe { libc::getpid() };
    // What:     `libc::setpgid(0, session_process)` makes this process lead a process group of its own.
    // Why:      Every child started afterwards inherits this group, so one signal to its negative
    //           number reaches the whole tree.
    let grouped = unsafe { libc::setpgid(0, session_process) };
    if grouped != 0 {
        let error = std::io::Error::last_os_error();
        // What:     `libc::getpgrp()` reads the current group number.
        // Why:      A process that already leads its own group is already in the wanted place.
        let current_group = unsafe { libc::getpgrp() };
        if current_group != session_process {
            return Err(error).context("putting the session in a process group of its own");
        }
    }
    // What:     `supervision_pipe()` makes a close-on-exec pipe.
    // Why:      Only the session process keeps its write end, so end of file tells the guard that the
    //           session process ended.
    let (read_end, write_end) = supervision_pipe()?;
    // What:     `std::env::current_exe()` names this binary's path.
    // Why:      The guard is a hidden mode of the same binary.
    let program = std::env::current_exe()
        .context("locating the session executable for its process-tree guard")?;
    // What:     `Command::new(program)` builds the guard start.
    // Why:      The guard receives the pipe's read end on standard input and the session group number.
    let mut command = Command::new(program);
    command
        .arg(SESSION_TREE_GUARD_ARGUMENT)
        .arg(session_process.to_string())
        .stdin(Stdio::from(read_end))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        // What:     `.process_group(0)` puts the guard in a new process group of its own.
        // Why:      The guard must not receive the session group's kill signal, or it could not end that group.
        .process_group(0);
    // What:     `with_message(command.spawn(), ...)` starts the guard and names it on failure.
    // Why:      Without a working guard the session must refuse to start.
    let _guard = with_message(
        command.spawn(),
        format_args!("starting the session process-tree guard"),
    )?;
    // What:     `std::mem::forget(write_end)` leaks the pipe's write end until the process exits.
    // Why:      The kernel closes it during process exit, even after `SIGKILL`, which wakes the guard.
    std::mem::forget(write_end);
    return Ok(());
}

/// Runs the session process-tree guard until the session's pipe closes,
/// then kills its process group.
///
/// What:
///      `pub fn guard_session_process_tree(session_group: u32) -> ExitCode`.
///  Reads standard input until end of file,
///      which the kernel sends when the session process dies,
///  then sends `SIGKILL` to the process group numbered `session_group`.
/// Why:
///       The pipe closes even when the session is killed with `SIGKILL`,
///      so the tree ends without cleanup
///  code in the session process itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function guardSessionProcessTree(sessionGroup: number): number {
///   while (read(0, buffer) > 0) {}
///   try { kill(-sessionGroup, 'SIGKILL'); } catch (e) { if (e.code !== 'ESRCH') return 1; }
///   return 0;
/// }
/// ```
pub fn guard_session_process_tree(session_group: u32) -> ExitCode {
    // What:     `loop { ... }` drains standard input until end of file.
    // Why:      The session never writes to the pipe; end of file means its write end closed during exit.
    loop {
        // What:     `let mut bytes = [0u8; 64]` is a small stack buffer for one read.
        // Why:      The guard only needs to notice end of file and discard any byte.
        let mut bytes = [0u8; 64];
        // What:     `libc::read(0, ...)` reads from standard input; it is unsafe because the pointer
        //           must name writable memory of the buffer's length.
        // Why:      A return of zero is end of file, and an error other than interruption ends the wait.
        let read = unsafe { libc::read(0, bytes.as_mut_ptr().cast(), bytes.len()) };
        if read == 0 {
            break;
        }
        if read < 0 {
            let error = std::io::Error::last_os_error();
            if error.raw_os_error() == Some(libc::EINTR) {
                continue;
            }
            break;
        }
    }
    // What:     `libc::pid_t::try_from(session_group)` converts the unsigned number to the signed
    //           process-group type, or fails when it is too large.
    // Why:      `kill` takes a signed process-group number, and a non-positive one would signal the
    //           guard itself or every process.
    let Ok(group) = libc::pid_t::try_from(session_group) else {
        return ExitCode::FAILURE;
    };
    if group <= 0 {
        return ExitCode::FAILURE;
    }
    // What:     `libc::kill(-group, libc::SIGKILL)` sends `SIGKILL` to every process of the session's
    //           process group.
    // Why:      `SIGKILL` cannot be caught or ignored, so the launcher, private bus, fcitx and hosted
    //           program all end with the session however it ended.
    let sent = unsafe { libc::kill(-group, libc::SIGKILL) };
    if sent != 0 {
        let error = std::io::Error::last_os_error();
        if error.raw_os_error() != Some(libc::ESRCH) {
            return ExitCode::FAILURE;
        }
    }
    return ExitCode::SUCCESS;
}

/// Runs the supervisor role until the session process ends or the helper exits.
///
/// What:
///      `pub fn supervise_helper(program: &OsStr, arguments: &[OsString]) -> Result<ExitCode>`.
///  Starts `program` with `arguments`,
///  prints its process number on stdout,
///  and watches standard input for end of file and the helper for exit.
///  At end of file it kills the helper and reaps it;
///      when the helper exits first it returns the helper's exit status as its own.
/// Why:
///       The session can then report a helper that exited and can rely on the helper ending
///  when the session is killed,
///  even though the helper's profile transition cleared its parent-death signal.
///  Optional arguments let the same supervisor run `speech-dispatcher` with its private config and socket.
///
/// # Errors
///
/// Fails when the helper cannot be started,
///  when reporting its number fails,
///  or when waiting on it fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function superviseHelper(program: string, args: string[]): number {
///   const child = spawn(program, args);
///   console.log(child.pid);
///   while (true) {
///     if (childExited(child)) return child.status;
///     if (pollStdin(25) === 'eof') { child.kill('SIGKILL'); child.wait(); return 0; }
///   }
/// }
/// ```
pub fn supervise_helper(
    program: &OsStr,
    arguments: &[OsString],
) -> Result<ExitCode> {
    // What:     `let mut command = Command::new(program);` builds the command that starts
    //           the helper from the path the session passed.
    // Why:      The helper's own stdin and stdout are replaced with the null device so it
    //           cannot consume the supervisor pipe or write to the session's pipes.
    let mut command = Command::new(program);
    let mut stdio_stderr = Stdio::null();
    if let Some(stderr_file) = std::env::var_os(HELPER_STDERR_FILE_VARIABLE) {
        match OpenOptions::new()
            .create(true)
            .append(true)
            .open(&stderr_file)
        {
            Ok(file) => stdio_stderr = Stdio::from(file),
            Err(error) => {
                tracing::warn!(
                    %error,
                    path = %std::path::Path::new(&stderr_file).display(),
                    "failed to open the helper standard-error log; discarding helper standard error",
                );
            }
        }
    }
    if std::env::var_os(HELPER_IGNORE_BROKEN_PIPE_VARIABLE).is_some() {
        ignore_broken_pipes_in_the_child(&mut command);
    }
    command
        .args(arguments)
        .env_remove(HELPER_IGNORE_BROKEN_PIPE_VARIABLE)
        .env_remove(HELPER_STDERR_FILE_VARIABLE)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(stdio_stderr);
    // What:     `with_message(command.spawn(), ...)` starts the helper and adds the helper
    //           path to any failure.
    // Why:      The session's error names the missing or failing helper.
    let mut helper = with_message(
        command.spawn(),
        format_args!("starting helper process {}", Path::new(program).display()),
    )?;
    // What:     `println!("{}", helper.id())` writes the helper's process number as one line.
    // Why:      The session keeps that number for diagnostics and tests; the supervisor's
    //           stdout is piped to the session for exactly this line.
    println!("{}", helper.id());
    // What:     `std::io::stdout().flush()` pushes the buffered line to the pipe at once.
    // Why:      Waiting for the line must not wait for the supervisor to exit.
    std::io::stdout()
        .flush()
        .context("reporting the helper process number")?;
    // What:     `loop { ... }` repeats until the helper exits or the session ends.
    // Why:      The supervisor has no events except the helper's exit and the pipe's end.
    let status: ExitStatus = loop {
        // What:     `helper.try_wait()` reaps the helper if it has exited, without blocking.
        // Why:      A helper that exits is reported to the session as a supervisor exit.
        let waited = helper
            .try_wait()
            .context("checking the supervised helper process")?;
        if let Some(status) = waited {
            break status;
        }
        // What:     `libc::pollfd` is the C structure naming descriptor 0 and the events
        //           `POLLIN` (readable data or end of file) to watch.
        // Why:      A timeout makes the loop return to the non-blocking helper check.
        let mut descriptor = libc::pollfd {
            fd: 0,
            events: libc::POLLIN,
            revents: 0,
        };
        // What:     `unsafe { libc::poll(&mut descriptor, 1, SUPERVISOR_POLL_MILLIS) }` waits
        //           up to the timeout for the pipe to become readable or close; it is unsafe
        //           because the pointer must name one valid pollfd.
        // Why:      End of file arrives as a readable descriptor that returns zero bytes.
        let polled = unsafe { libc::poll(&mut descriptor, 1, SUPERVISOR_POLL_MILLIS) };
        if polled < 0 {
            let error = std::io::Error::last_os_error();
            if error.raw_os_error() == Some(libc::EINTR) {
                continue;
            }
            return Err(error)
                .context("waiting for the session process while supervising a helper");
        }
        if polled == 0 {
            continue;
        }
        // What:     `descriptor.revents & (...) != 0` tests the bits the kernel set.
        // Why:      Data, hangup, error, or an invalid descriptor all mean the watch ended.
        let changed =
            descriptor.revents & (libc::POLLIN | libc::POLLHUP | libc::POLLERR | libc::POLLNVAL);
        if changed == 0 {
            continue;
        }
        // What:     `let mut byte: u8 = 0;` is one byte of storage for the read below.
        // Why:      End of file is detected by reading and getting zero bytes.
        let mut byte: u8 = 0;
        // What:     `unsafe { libc::read(0, ...) }` reads one byte from the pipe; it is
        //           unsafe because the pointer must name writable memory of at least one byte.
        // Why:      A closed write end returns zero here; the supervisor then kills the helper.
        let read = unsafe { libc::read(0, std::ptr::addr_of_mut!(byte).cast(), 1) };
        if read == 0 {
            stop_helper(&mut helper)?;
            // What:     `ExitCode::SUCCESS` is the successful process status.
            // Why:      Normal session shutdown closed the pipe; nothing failed.
            return Ok(ExitCode::SUCCESS);
        }
        if read < 0 {
            let error = std::io::Error::last_os_error();
            if error.raw_os_error() == Some(libc::EINTR) {
                continue;
            }
            return Err(error).context("reading the session's supervision pipe");
        }
    };
    // What:     `ExitCode::from(helper_exit_code(status))` turns the helper's status into the
    //           supervisor's process status.
    // Why:      The session sees the helper exited and reports the same status.
    return Ok(ExitCode::from(helper_exit_code(status)));
}

/// Makes `command`'s child start with `SIGPIPE` ignored,
///  which `exec` preserves.
///
/// What:
///      `fn ignore_broken_pipes_in_the_child(command: &mut Command)`.
/// Why:
///       Rust restores the default disposition in a child before running `pre_exec`,
///  so the hook is where ignoring survives into the helper.
///  A write to a closed pipe then fails with an error instead of ending the helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// command.beforeExec(() => process.on('SIGPIPE', 'ignore'));
/// ```
fn ignore_broken_pipes_in_the_child(command: &mut Command) {
    // What:     `unsafe { command.pre_exec(...) }` runs the hook in the child between fork and exec.
    // Why:      Only the async-signal-safe `signal` call runs there.
    unsafe {
        command.pre_exec(ignore_broken_pipes);
    }
}

/// The `pre_exec` hook that ignores `SIGPIPE`.
fn ignore_broken_pipes() -> std::io::Result<()> {
    // What:     `libc::signal(libc::SIGPIPE, libc::SIG_IGN)` sets the disposition and returns
    //           `SIG_ERR` on failure.
    // Why:      An ignored signal stays ignored across `exec`.
    let previous = unsafe { libc::signal(libc::SIGPIPE, libc::SIG_IGN) };
    if previous == libc::SIG_ERR {
        return Err(std::io::Error::last_os_error());
    }
    return Ok(());
}

/// Ends the supervised helper and waits until the operating system reaps it.
///
/// What:
///      `fn stop_helper(helper: &mut Child) -> Result<()>`.
/// Why:
///       The supervisor must not exit while its helper still runs.
///
/// # Errors
///
/// Fails when waiting for the helper fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopHelper(helper: ChildProcess): void {
///   helper.kill('SIGKILL');
///   helper.wait();
/// }
/// ```
fn stop_helper(helper: &mut Child) -> Result<()> {
    // What:     `helper.kill()` sends `SIGKILL`; it may fail if the helper exited a moment ago.
    // Why:      That race is harmless because `wait` below still reaps the exited helper.
    if let Err(error) = helper.kill() {
        let waited = helper
            .try_wait()
            .context("checking the supervised helper process before stopping it")?;
        if waited.is_none() {
            return Err(error).context("ending the supervised helper process");
        }
    }
    // What:     `helper.wait()` blocks until the helper is reaped.
    // Why:      A killed process must not stay a zombie in the supervisor.
    helper
        .wait()
        .context("waiting for the supervised helper process")?;
    return Ok(());
}

/// Converts an exit status into an unsigned process status byte.
///
/// What:
///      `fn helper_exit_code(status: ExitStatus) -> u8`.
///  An exit code keeps its low byte;
///  a signal gets the shell convention 128 plus the signal number.
/// Why:
///       The supervisor's own status carries the helper's fate to the session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function helperExitCode(status: ExitStatus): number {
///   if (status.code !== null) return status.code & 0xff;
///   if (status.signal !== null) return 128 + status.signal;
///   return 1;
/// }
/// ```
fn helper_exit_code(status: ExitStatus) -> u8 {
    if let Some(code) = status.code() {
        return code as u8;
    }
    if let Some(signal) = status.signal() {
        return (128 + signal) as u8;
    }
    // What:     `1` is the conventional failure status when neither field is known.
    // Why:      Unknown fate must not report success.
    return 1;
}

/// Unit tests for what a supervised helper inherits.
#[cfg(test)]
#[path = "helper_process_lifetime_tests.rs"]
mod tests;
