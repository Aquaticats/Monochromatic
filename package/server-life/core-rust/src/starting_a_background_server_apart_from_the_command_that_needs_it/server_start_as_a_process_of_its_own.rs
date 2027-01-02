//! What:
//!  Starts a server's program as a process that outlives the command,
//!  the terminal and the shell that started it:
//!  a session of its own,
//!  no standard input,
//!  its output in a file,
//!  and whatever it is to listen at given in its arguments rather than inherited.
//!  `BackgroundServer`,
//!  declared here,
//!  is what a caller fills in for this start and for the one through a service manager.
//! Why:
//!   A command that exits must leave the server running,
//!  and a terminal that closes or a shell that is killed must not take it along.
//!  `setsid()` gives one new session and process group,
//!  so the server has no controlling terminal,
//!  no `SIGHUP` from one,
//!  and can be signalled as a group when it has to be replaced
//!  (Bazel's `daemonize` does the same:
//!  `setsid` then `execv`,
//!  `src/main/tools/daemonize.cc`).
//!  Two processes are forked:
//!  the middle one only forks the server and exits,
//!  so the command waits for a known child and reaps it,
//!  and the server itself is nobody's child that anyone waits for.
//!  Nothing is allocated between a fork and the `execv`:
//!  the program's name,
//!  its arguments and the two descriptors are made whole before the first fork,
//!  because a caller may have threads and a fork of a threaded process may only call async-signal-safe functions until
//!  it execs.
//!  The server also starts in no directory of the command's and with no descriptor of it above the standard three:
//!  a script,
//!  a harness or a `make` jobserver waits for the end of a descriptor a server that outlives the command
//!  would otherwise hold for hours,
//!  and the directory it kept would stay in use after the command that stood in it ended.
//!  The server inherits the command's environment:
//!  what the server's own children are given is the server's to say
//!  (a caller lays its own values over it for each child).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! startAsAProcessOfItsOwn({ program, arguments, log }); // fork, fork, setsid, dup2, execv
//! ```

/// Import the two calls that read and put back what a process does on a signal.
/// What:
///     `the_action_in_place(signal)` reads the action this process has for one signal,
///     and `put_the_action_back(signal, &action)` sets it again.
///     Both stand in this library's folder of retried starts.
/// Why:
///     The child puts the action for `SIGPIPE` back when its `execv` fails,
///     which is the rule every replacement of a process follows here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theActionInPlace, putTheActionBack } from '../a_start_that_is_tried_again_and_output_that_outlives_the_command/start_retry.js';
/// ```
#[cfg(unix)]
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::start_retry::{
    put_the_action_back,
    the_action_in_place,
};
/// Import the text type the C system calls take.
/// What:
///     `CString` is an owned text that ends in one zero byte and holds no other,
///     which is the form C functions read;
///     its siblings are `String` (UTF-8,
///     no closing zero byte) and `OsString` (the operating system's own bytes,
///     no closing zero byte).
/// Why:
///     `execv` takes its program and its words in this form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a string is handed to `child_process.spawn` as it is.
/// ```
#[cfg(unix)]
use std::ffi::CString;
/// Import the borrowed form of the operating system's text.
/// What:
///     `OsStr` is a borrowed view of text as the operating system holds it,
///     which need not be UTF-8;
///     `&str` is its UTF-8 sibling.
/// Why:
///     `text_argument` turns a text a caller wrote into one argument through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string.
/// ```
use std::ffi::OsStr;
/// Import the owned form of the operating system's text.
/// What:
///     `OsString` owns its bytes,
///     where `OsStr` only borrows them.
/// Why:
///     A server's arguments are kept in `BackgroundServer` after the caller's own values are gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string.
/// ```
use std::ffi::OsString;
/// Import the descriptor type that closes itself.
/// What:
///     `OwnedFd` is an open file descriptor (the small number a process reads and writes a file through)
///     that is closed when the value goes out of use;
///     a plain `i32` is its sibling,
///     which closes nothing.
/// Why:
///     The null device and the log are opened before the forks,
///     and every early return must close them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FileHandle } from 'node:fs/promises';
/// ```
#[cfg(unix)]
use std::os::fd::OwnedFd;
/// Import the view of a path or an argument as its bytes.
/// What:
///     `OsStrExt` adds `as_bytes` to the operating system's text on Unix systems.
/// Why:
///     A `CString` is made from bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.from(text);
/// ```
#[cfg(unix)]
use std::os::unix::ffi::OsStrExt;
/// Import the permission bits of a file that is being created.
/// What:
///     `OpenOptionsExt` adds `mode` to the options a file is opened with.
/// Why:
///     A log this start creates is readable by the account alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// openSync(path, 'a', 0o600);
/// ```
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
/// Import the borrowed path type.
/// What:
///     `Path` is a borrowed view of a file path;
///     `PathBuf` is its owned sibling.
/// Why:
///     `argument` only reads the path it is lent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string.
/// ```
use std::path::Path;
/// Import the owned path type.
/// What:
///     `PathBuf` owns its path,
///     where `Path` only borrows one.
/// Why:
///     `BackgroundServer` keeps the program's path and the log's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string.
/// ```
use std::path::PathBuf;

/// How long the middle process is waited for before the start is called done anyway.
/// It forks and exits,
/// which is a few system calls;
/// a bound keeps a stopped machine from holding a command at a wait nobody watches.
#[cfg(unix)]
pub(crate) const MIDDLE_PROCESS_WAIT: std::time::Duration = std::time::Duration::from_secs(2);

/// What:
///  `BackgroundServer` is everything a start of any server needs,
///  by either route of this folder.
///  A `struct` is a record type.
///  `PathBuf` is an owned file path,
///  `Vec<OsString>` a growable list of arguments as the operating system's own text
///  (`Vec<String>`,
///  its sibling,
///  holds only UTF-8),
///  and `Option<PathBuf>` a path that may be absent,
///  which TypeScript writes `string | undefined`.
/// Why:
///  A caller fills one value and hands it to whichever start it uses,
///  so both routes start the same program with the same words and the same file.
///  The fields name no operating system:
///  a program,
///  its arguments,
///  a file,
///  and a manager only where the caller knows of one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BackgroundServer = { program: string; arguments: string[]; log: string; manager?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BackgroundServer {
    /// The program to run.
    pub program: PathBuf,
    /// Its arguments,
    /// without the program's own name.
    pub arguments: Vec<OsString>,
    /// The file its standard output and standard error are appended to.
    pub log: PathBuf,
    /// The client program of a service manager that may be asked to look after the server,
    /// and nothing when the caller knows of none.
    /// The plain start (`start_as_a_process_of_its_own`) never reads it.
    pub manager: Option<PathBuf>,
}

/// What:
///  Starts `server` as a process of its own and returns once the middle process is gone,
///  with the number of the server's process when the middle process reported one.
///  `&BackgroundServer` lends the value for the call,
///  and `std::io::Result<Option<i32>>` is either an error of the system
///  or a process number that may be absent.
/// Why:
///   The caller learns in its own way that the server answers;
///  this function only makes the process exist,
///  so it never reads or writes the server's own files.
///  A refusal to open the log or the null device is the caller's to report:
///  that is a start that cannot happen,
///  unlike a server that starts and then exits,
///  which leaves its reason in the log.
///
/// # Errors
///
/// The null device or the log cannot be opened,
/// the log is not a regular file,
/// the program or an argument holds a zero byte,
/// or the system refuses the pipe,
/// the fork or the wait for the middle process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startAsAProcessOfItsOwn(server) // throws only when nothing could be started
/// ```
#[cfg(unix)]
pub fn start_as_a_process_of_its_own(server: &BackgroundServer) -> std::io::Result<Option<i32>> {
    // What: the null device is opened for reading, `?` hands an error to the caller, and `.into()` turns the opened
    //       file into the bare descriptor that owns it (`OwnedFd`).
    // Why:  the server's standard input is this device, so a read of it ends at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nothing = openSync('/dev/null', 'r');
    // ```
    let nothing: OwnedFd = std::fs::OpenOptions::new()
        .read(true)
        .open("/dev/null")?
        .into();
    // What: A log that is not a plain file is no log: nothing is started into a pipe or a device a reader may never drain.
    // Why:  A named pipe at `<instance>.log` held every start for ever, because the append waits for a reader that
    //       never comes; the check is a stat, so nothing is opened before the type is known.
    if let Ok(metadata) = std::fs::metadata(&server.log)
        && !metadata.file_type().is_file()
    {
        // What: `Err(...)` is the failure answer of a `Result`, `std::io::Error::other` makes an error from a sentence,
        //       and `format!` builds that sentence with the log's path in it.
        // Why:  the person has to know which file stands in the way.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`the file the service's output goes to, ${server.log}, is not a regular file, ...`);
        // ```
        return Err(std::io::Error::other(format!(
            "the file the service's output goes to, {}, is not a regular file, so the service was not started; remove it and \
             run the command again",
            server.log.display()
        )));
    }
    // What: the log is opened to append, made with the account's own permission bits when it is not there.
    // Why:  the server's two output streams are this file, and what a server started before wrote stays in it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const log = openSync(server.log, 'a', 0o600);
    // ```
    let log: OwnedFd = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .mode(0o600)
        .open(&server.log)?
        .into();
    // What: `CString::new(bytes)` adds the closing zero byte and refuses bytes that hold one already, and `match` reads
    //       the two answers: `Ok` is the made text, `Err` the refusal.
    // Why:  `execv` reads a text up to its first zero byte, so a path holding one would name another file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (server.program.includes('\0')) throw new Error("the service program's path holds a zero byte");
    // ```
    let program: CString = match CString::new(server.program.as_os_str().as_bytes()) {
        Ok(program) => program,
        Err(_nul) => {
            return Err(std::io::Error::other(
                "the service program's path holds a zero byte",
            ));
        }
    };
    // What: `Vec::with_capacity(n)` is an empty list with room for `n` entries, and the loop fills it, one `CString` for
    //       each argument.
    // Why:  every word is made before the fork, where allocating is still allowed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argumentsAsText = server.arguments.map(refuseAZeroByte);
    // ```
    let mut arguments: Vec<CString> = Vec::with_capacity(server.arguments.len());
    for argument in &server.arguments {
        arguments.push(match CString::new(argument.as_os_str().as_bytes()) {
            Ok(word) => word,
            Err(_nul) => {
                return Err(std::io::Error::other(
                    "an argument of the service holds a zero byte",
                ));
            }
        });
    }
    // What: `execv` takes a list of addresses of texts that ends in an empty address: the program's name, each argument,
    //       then `std::ptr::null()`. `*const libc::c_char` is the address of a C text, and `as_ptr` reads it.
    // Why:  the list is built here, before the fork, for the same reason as the texts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argv = [program, ...argumentsAsText];
    // ```
    let mut pointers: Vec<*const libc::c_char> = Vec::with_capacity(arguments.len() + 2);
    pointers.push(program.as_ptr());
    for argument in &arguments {
        pointers.push(argument.as_ptr());
    }
    pointers.push(std::ptr::null());
    // What: `as_raw_fd` reads the plain number of a descriptor, without giving up who closes it.
    // Why:  the child's system calls take numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nothingFd = nothing.fd;
    // ```
    let nothing_fd: i32 = std::os::fd::AsRawFd::as_raw_fd(&nothing);
    let log_fd: i32 = std::os::fd::AsRawFd::as_raw_fd(&log);
    return spawn_twice(program_ptr(program.as_ptr()), pointers, nothing_fd, log_fd);
}

/// The program pointer as an integer,
/// because a pointer is not `Send` and the fork's child reads it after the split.
#[cfg(unix)]
fn program_ptr(program: *const libc::c_char) -> usize {
    return program as usize;
}

/// What:
///  Closes every descriptor of this process above the standard three,
///  from the child before it execs.
/// Why:
///  A descriptor the caller left open is the caller's,
///  and a server that outlives the caller must not keep it:
/// `close_range` does it in one call,
///  and the loop is for a kernel older than 5.9.
///  It is called by its number,
///  through `syscall`,
///  because the musl C library has no `close_range` function and the music player also builds for Alpine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { close_range(3, ~0, 0) } catch { for (let fd = 3; fd < 1024; fd++) close(fd) }
/// ```
#[cfg(unix)]
fn close_every_descriptor_above_the_standard_three() {
    // The call's three arguments, typed as the kernel declares them.
    let first: libc::c_uint = 3;
    let last: libc::c_uint = libc::c_uint::MAX;
    let flags: libc::c_uint = 0;
    // SAFETY: `close_range` and `close` take numbers and touch no memory of this process; the descriptors this start opened
    //  were moved to the standard three before this call, so nothing the server needs is closed.
    unsafe {
        if libc::syscall(libc::SYS_close_range, first, last, flags) == 0 {
            return;
        }
        for descriptor in 3..1024 {
            libc::close(descriptor);
        }
    }
}

/// What:
///  The two forks and the middle process's wait,
/// which is the part that must not allocate.
/// Why:
///   Keeping the unsafe part in one small function keeps every later call in the child provably async-signal-safe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const middle = fork(); if (middle === 0) { const server = fork(); if (server === 0) become(program, argv, nullFd, logFd); _exit(0); } waitpid(middle);
/// ```
#[cfg(unix)]
fn spawn_twice(
    program: usize,
    pointers: Vec<*const libc::c_char>,
    nothing_fd: i32,
    log_fd: i32,
) -> std::io::Result<Option<i32>> {
    // The number of the server, written by the middle process so the caller can name it: a pipe's two ends, closed on exec.
    let mut ends: [libc::c_int; 2] = [0, 0];
    // SAFETY: `pipe2` writes two descriptors it creates, and the array has room for both.
    let made: libc::c_int = unsafe { libc::pipe2(ends.as_mut_ptr(), libc::O_CLOEXEC) };
    if made != 0 {
        return Err(std::io::Error::last_os_error());
    }
    let (reading, writing): (libc::c_int, libc::c_int) = (ends[0], ends[1]);
    // SAFETY: nothing between this fork and `_exit` or `execv` allocates, takes a lock or touches state the parent owns.
    let middle: libc::pid_t = unsafe { libc::fork() };
    if middle < 0 {
        return Err(std::io::Error::last_os_error());
    }
    if middle == 0 {
        // SAFETY: as above; the middle process only forks, writes one number, exits, or becomes the server.
        unsafe {
            libc::close(reading);
            let server: libc::pid_t = libc::fork();
            if server < 0 {
                libc::close(writing);
                libc::_exit(1);
            }
            if server == 0 {
                become_the_server(program, pointers.as_ptr(), nothing_fd, log_fd);
            }
            let mut text: [u8; 24] = [0; 24];
            let digits: &[u8] = decimal_of(server, &mut text);
            let _written: libc::ssize_t =
                libc::write(writing, digits.as_ptr().cast(), digits.len());
            libc::close(writing);
            libc::_exit(0);
        }
    }
    // SAFETY: the write end belongs to the child from here on.
    unsafe { libc::close(writing) };
    let waited: std::io::Result<()> = wait_for_the_middle_process(middle);
    let pid: Option<i32> = read_the_number(reading);
    // SAFETY: the read end belongs to this process and is closed once.
    unsafe { libc::close(reading) };
    waited?;
    return Ok(pid);
}

/// The decimal text of a process number,
/// written into `buffer` from its end,
/// which allocates nothing.
#[cfg(unix)]
fn decimal_of(
    number: libc::pid_t,
    buffer: &mut [u8; 24],
) -> &[u8] {
    let mut at: usize = buffer.len();
    let mut left: u32 = u32::try_from(number).unwrap_or(0);
    if left == 0 {
        at -= 1;
        buffer[at] = b'0';
    }
    while left > 0 {
        at -= 1;
        buffer[at] = b'0' + u8::try_from(left % 10).unwrap_or(0);
        left /= 10;
    }
    return &buffer[at..];
}

/// What:
///  The number the middle process wrote,
///  read bounded so a middle process that died before writing costs no wait.
/// Why:
///   A control reads the server's session from the number;
/// a read that found nothing is no number and never a failure of the start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readTheNumber(fd) // poll 2 s, read at most 24 bytes, parse
/// ```
#[cfg(unix)]
fn read_the_number(reading: libc::c_int) -> Option<i32> {
    let deadline: std::time::Instant = std::time::Instant::now() + MIDDLE_PROCESS_WAIT;
    loop {
        let mut waiting: libc::pollfd = libc::pollfd {
            fd: reading,
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: one descriptor this process owns is asked about, with its own structure.
        let ready: libc::c_int = unsafe { libc::poll(&raw mut waiting, 1, 0) };
        if ready > 0 {
            let mut text: [u8; 24] = [0; 24];
            // SAFETY: the buffer has room for the bytes the child writes.
            let read: libc::ssize_t =
                unsafe { libc::read(reading, text.as_mut_ptr().cast(), text.len()) };
            if read <= 0 {
                return None;
            }
            let digits: &str =
                std::str::from_utf8(&text[..usize::try_from(read).unwrap_or(0)]).ok()?;
            return digits.trim().parse().ok();
        }
        if std::time::Instant::now() >= deadline {
            return None;
        }
        // The pause is on the caller's own thread: no task awaits this start, and the wait ends at `MIDDLE_PROCESS_WAIT`.
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

/// What:
///  Becomes the server:
///  a session of its own,
///  the root directory,
///  standard input from the null device,
///  standard output and error to the log,
///  and then the program.
/// Why:
///   Every call here is async-signal-safe;
/// a failure is the child's death with status 127 and the caller's waiting for an answer names the log.
///  The action this process had for `SIGPIPE` is read before the replacement and put back after it,
///  which is the rule the repository's scan over process replacement holds every release file to,
///  and here it costs two calls on a path that ends the child:
///  nothing is written after the `execv` that fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// setsid(); chdir('/'); dup2(nullFd, 0); dup2(logFd, 1); dup2(logFd, 2); close_range(3, ~0); const before = actionInPlace(SIGPIPE); execv(program, argv); putTheActionBack(SIGPIPE, before); _exit(127);
/// ```
#[cfg(unix)]
fn become_the_server(
    program: usize,
    pointers: *const *const libc::c_char,
    nothing_fd: i32,
    log_fd: i32,
) -> ! {
    // SAFETY: before the `execv`, only async-signal-safe calls run, and every argument was made whole before the fork.
    unsafe {
        let _session: libc::pid_t = libc::setsid();
        // What: The server starts in no directory of the caller's.
        // Why:  A directory the first command stood in stayed in use by the server, and a person later removed it; the
        //       server needs a directory that is always there and belongs to nobody's work.
        let _no_directory: libc::c_int = libc::chdir(c"/".as_ptr());
        // What: The server's own three descriptors are put in place first, and only then is everything above them closed.
        // Why:  The descriptors this start opened are above the standard three, so closing first left the child holding the
        //       caller's standard output and error, which reads as a process that outlived its command.
        libc::dup2(nothing_fd, libc::STDIN_FILENO);
        libc::dup2(log_fd, libc::STDOUT_FILENO);
        libc::dup2(log_fd, libc::STDERR_FILENO);
        close_every_descriptor_above_the_standard_three();
        let before: libc::sigaction = the_action_in_place(libc::SIGPIPE);
        libc::execv(program as *const libc::c_char, pointers);
        put_the_action_back(libc::SIGPIPE, &before);
        libc::_exit(127);
    }
}

/// What:
///  Waits for the middle process,
///  bounded,
///  and gives what it said.
/// Why:
///   Reaping it while the command is alive leaves no zombie in the command;
/// the bound is a stopped machine's,
///  never an ordinary wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadline = now + MIDDLE_PROCESS_WAIT; while (now < deadline) { if (waitpid(middle, WNOHANG).done) return; sleep(1ms); }
/// ```
#[cfg(unix)]
fn wait_for_the_middle_process(middle: libc::pid_t) -> std::io::Result<()> {
    let deadline: std::time::Instant = std::time::Instant::now() + MIDDLE_PROCESS_WAIT;
    let mut status: libc::c_int = 0;
    loop {
        // SAFETY: the one child awaited is the middle process, by its own number.
        let waited: libc::pid_t = unsafe { libc::waitpid(middle, &raw mut status, libc::WNOHANG) };
        if waited == middle {
            return Ok(());
        }
        if waited < 0 {
            let error: std::io::Error = std::io::Error::last_os_error();
            // A signal that interrupted the wait is asked again; anything else is the caller's to know about.
            if error.kind() != std::io::ErrorKind::Interrupted {
                return Err(error);
            }
        }
        if std::time::Instant::now() >= deadline {
            return Ok(());
        }
        // The pause is on the caller's own thread: a forked child is no wait a runtime can end, and the pause ends at its
        // bound.
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

/// What:
///  A path as the text an argument list keeps:
///  `as_os_str` views the path as the operating system's text,
///  and `to_os_string` copies it into an owned one.
/// Why:
///  The character strings the `execv` takes are made from these words before the first fork,
///  so a caller that names a socket or a folder hands it over as the argument it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const argument = (path: string): string => path;
/// ```
pub fn argument(path: &Path) -> OsString {
    return path.as_os_str().to_os_string();
}

/// What:
///  One text as an argument.
/// Why:
///  A word a caller writes itself,
///  such as the words that select a program's server mode,
///  is one word of the argument list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const textArgument = (text: string): string => text;
/// ```
pub fn text_argument(text: &str) -> OsString {
    return OsStr::new(text).to_os_string();
}

/// Controls of the detached start stay out of the release executable.
#[cfg(test)]
#[path = "server_start_as_a_process_of_its_own_tests.rs"]
mod tests;
