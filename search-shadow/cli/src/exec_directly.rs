//! What:
//! The one system call that replaces this process with the program it was given,
//! and the argument list and environment it is given,
//! with no shell in between.
//! Why:
//! `std::process::Command::exec` ends in `execvp`,
//! and `execvp` answers a file the kernel refuses with `ENOEXEC` by running `/bin/sh` on it.
//! A file this crate starts through `/proc/self/fd/<n>` is closed-on-exec,
//! so that shell finds the descriptor closed and prints `/bin/sh: /proc/self/fd/3: No such file or directory`,
//! with the status of "command not found":
//! a message that names no tool,
//! in place of this crate's own line.
//! `execve` makes no such retry,
//! so the kernel's own answer comes back to the caller,
//! which prints the one line about it.
//! What replacing the process gave up besides `execvp`:
//! the standard library resets the pipe signal before the program it starts,
//! and this file does the same,
//! because an ignored disposition survives the start
//! (`reset_the_pipe_signal`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // No Node equivalent: `execve` replaces the running process, and Node cannot replace itself.
//! export function execDirectly(start: DirectStart): Error
//! ```

/// What:
/// `use std::ffi::CString;` imports the owned text whose bytes end with a zero,
/// which is how the operating system reads a path,
/// an argument and an environment entry.
/// The siblings are `String` (always valid UTF-8 and not zero-terminated) and `OsString` (which keeps bytes but adds no
/// zero).
/// Why:
/// The system call takes pointers to zero-terminated text,
/// and `CString` is the type that guarantees the zero.
use std::ffi::CString;

/// What:
/// `use std::ffi::{c_char, c_int};` imports the two C types the system call's signature uses:
/// `c_char` is one byte of text,
/// and `c_int` is the 32-bit integer a system call answers with.
/// Why:
/// The call below is declared in the C library with exactly these types,
/// and a pointer of another type would not compile.
use std::ffi::{
    c_char,
    c_int,
};

/// What:
/// `use std::ffi::{OsStr, OsString};` imports the borrowed and the owned operating-system text,
/// which carries bytes that are not valid UTF-8.
/// Why:
/// A path or an argument may hold any byte,
/// and the environment this crate passes on may hold it too.
use std::ffi::{
    OsStr,
    OsString,
};

/// What:
/// `use std::io::Error;` imports the type a failed system call is reported as.
/// Why:
/// The caller chooses the line it prints by the error's kind and by the kernel's own number.
use std::io::Error;

/// What:
/// `use std::os::unix::ffi::OsStrExt;` imports a trait that adds `.as_bytes()` to `OsStr`.
/// Why:
/// The bytes of a path,
/// an argument and an environment entry are what the C strings are built from.
use std::os::unix::ffi::OsStrExt;

/// What:
/// `pub struct DirectStart<'a>` is what the caller hands the system call:
/// the path to start,
/// what the program is called in its own argument list,
/// the arguments after that name,
/// and the one environment variable this start adds.
/// `'a` is a lifetime:
/// every field only borrows text the caller owns,
/// so building this record copies nothing.
/// Why:
/// One record keeps the four values together,
/// and the name at the front of the argument list is not the same value as the path:
/// some programs pick what they do by the name they were started under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DirectStart = { program: Buffer; argumentZero: Buffer; arguments: Buffer[]; added: [string, string] };
/// ```
pub struct DirectStart<'a> {
    /// The path handed to the kernel:
    /// `/proc/self/fd/<n>` for the file that was checked while open,
    /// or the path the program was found at.
    pub program: &'a OsStr,
    /// What the program is called in its own argument list (`argv[0]`),
    /// which is the path a person typed.
    pub argument_zero: &'a OsStr,
    /// The arguments after `argv[0]`,
    /// byte for byte as this process received them.
    pub arguments: &'a [OsString],
    /// The name of the one environment variable this start adds,
    /// which is the arrival marker (`shadow_identity.rs`).
    pub added_variable: &'a str,
    /// The value of that variable.
    pub added_value: &'a str,
}

/// What:
/// `pub fn exec_directly(start: DirectStart<'_>) -> Error` replaces this process with the program and never returns
/// when it worked.
/// Why:
/// A returned value is always a failure,
/// and the caller prints this crate's line about it;
/// the process is gone on success,
/// so no line of this function can run after a start that worked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function execDirectly(start: DirectStart): Error {
///   // Not possible in Node.
/// }
/// ```
pub fn exec_directly(start: DirectStart<'_>) -> Error {
    // What:     `as_c_string(...)` turns the path's bytes into the zero-terminated text the call takes; `match` picks
    // the branch for the success case and for text a zero byte makes impossible.
    // Why:      A path cannot hold a zero byte, so `Err` here means the caller handed this function something no
    // start could use, and it is reported like any other refused start.
    let program: CString = match as_c_string(start.program.as_bytes()) {
        Ok(text) => text,
        Err(error) => return error,
    };

    // The argument list starts with the program's own name (`argv[0]`), which is the field `argument_zero`.
    let mut argument_strings: Vec<CString> = Vec::new();
    // What:     The name is turned into zero-terminated text the same way the path was.
    // Why:      `argv` is a list of zero-terminated texts, and its first entry is that name.
    match as_c_string(start.argument_zero.as_bytes()) {
        Ok(text) => argument_strings.push(text),
        Err(error) => return error,
    }
    // What:     `for argument in start.arguments` walks the borrowed arguments, and each becomes one more entry.
    // Why:      Every argument reaches the program byte for byte, whatever its encoding.
    for argument in start.arguments {
        match as_c_string(argument.as_bytes()) {
            Ok(text) => argument_strings.push(text),
            Err(error) => return error,
        }
    }
    // What:     `argument_pointers` is the list of addresses the call reads; `std::ptr::null()` at the end marks where
    // the list stops.
    // Why:      The kernel reads a C array of addresses terminated by a null one, and it does not know the length.
    let mut argument_pointers: Vec<*const c_char> = Vec::new();
    for argument in &argument_strings {
        argument_pointers.push(argument.as_ptr());
    }
    argument_pointers.push(std::ptr::null());

    let mut environment_strings: Vec<CString> = Vec::new();
    // What:     `std::env::vars_os()` yields every variable of this process as a borrowed name and value.
    // Why:      `execve` takes the whole environment, so the inherited one is copied into this list entry by entry.
    for (name, value) in std::env::vars_os() {
        // A marker this process inherited is dropped: the one this start adds is the only one that may stand, or a
        // program further down would read the stale one.
        if name.as_os_str() == OsStr::new(start.added_variable) {
            continue;
        }
        let entry: Vec<u8> = environment_entry(&name, &value);
        match as_c_string(&entry) {
            Ok(text) => environment_strings.push(text),
            Err(error) => return error,
        }
    }
    // The arrival marker is added here, because this start does not go through `Command`, which is what adds it on the
    // spawn path.
    let marker: Vec<u8> = environment_entry(
        OsStr::new(start.added_variable),
        OsStr::new(start.added_value),
    );
    match as_c_string(&marker) {
        Ok(text) => environment_strings.push(text),
        Err(error) => return error,
    }
    // What:     `environment_pointers` is the same kind of address list for the environment, ended by a null address.
    // Why:      The kernel reads it exactly as it reads `argv`.
    let mut environment_pointers: Vec<*const c_char> = Vec::new();
    for entry in &environment_strings {
        environment_pointers.push(entry.as_ptr());
    }
    environment_pointers.push(std::ptr::null());

    // What:     `reset_the_pipe_signal()` puts `SIGPIPE` back to the action a program started by a shell starts with,
    // and answers the system's reason when the kernel refuses.
    // Why:      An ignored disposition survives `execve`, and this process started with the pipe signal ignored
    // because Rust's start-up code sets it that way: the tool would print a broken-pipe error where a direct run
    // dies quietly of the signal.
    // Gotcha:   The reset must be the last thing done to the process, because it changes this process rather than
    // the environment the call takes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refusedReset: Error | undefined = resetThePipeSignal();
    // if (refusedReset !== undefined) return refusedReset;
    // ```
    if let Err(error) = reset_the_pipe_signal() {
        return error;
    }
    // What:     `libc::execve` is the system call itself: it gives the kernel the path, the argument list and the
    // environment, and the kernel replaces this process with the program.
    // Why:      It is the only call that starts a program without a shell between the file and the kernel.
    // Gotcha:   This is `unsafe` code: the compiler cannot check that the three addresses point at arrays the kernel
    // reads correctly. They are built above, and every text lives in a `CString` that outlives this call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refused: number = execve(program, argumentPointers, environmentPointers);
    // ```
    let refused: c_int = unsafe {
        libc::execve(
            program.as_ptr(),
            argument_pointers.as_ptr(),
            environment_pointers.as_ptr(),
        )
    };
    // What:     `-1` is the one value the call returns, and it returns only when the start did not happen.
    // Why:      Reading the system's own error here is what lets the caller name the cause.
    if refused == -1 {
        return Error::last_os_error();
    }
    // What:     `Error::other` wraps a sentence with no system error number attached.
    // Why:      The call never reports a success this way, so this line is reachable only if the system call breaks
    // its own contract, and a caller still gets a failure rather than a silent return.
    return Error::other("the system call to start the program returned without starting it");
}

/// What:
/// `fn reset_the_pipe_signal() -> Result<(), Error>` sets the `SIGPIPE` disposition to the default action,
/// which ends the process.
/// Why:
/// Rust's start-up code sets `SIGPIPE` to "ignore" for every Rust program,
/// and the standard library's own start resets it before the program it starts;
/// an ignored disposition survives `execve`,
/// so a start that replaces the process directly hands the tool a disposition no direct run gives it.
/// The cost a person saw:
/// `egrep PATTERN FILE | head -1` printed `grep: write error: Broken pipe` and ended with status 2,
/// where the same pipe ended the real tool quietly with `SIGPIPE`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resetThePipeSignal(): Error | undefined {
///   if (signal('SIGPIPE', 'SIG_DFL') === SIG_ERR) return osError();
///   return undefined;
/// }
/// ```
fn reset_the_pipe_signal() -> Result<(), Error> {
    // What:     `libc::signal(libc::SIGPIPE, libc::SIG_DFL)` sets one signal's disposition in one call:
    // the first argument names the signal (`SIGPIPE`, the one a write to a pipe nobody reads sends),
    // the second is the action (`SIG_DFL`, the action the signal has by default, which ends the process),
    // and the answer is the disposition it replaced.
    // Why:      This is the same call the standard library makes before it starts a program, and it is the only place
    // the disposition can be undone for the tool, because the tool is started by this very process.
    // Gotcha:   The call is `unsafe` because a wrong action would make the kernel jump to a bad address;
    // `SIG_DFL` is a number, so no address is involved.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const previous = signal(SIGPIPE, SIG_DFL);
    // ```
    let previous: libc::sighandler_t = unsafe { libc::signal(libc::SIGPIPE, libc::SIG_DFL) };
    // What:     `libc::SIG_ERR` is the one answer that says the call did not happen, and
    // `Error::last_os_error()` is the system's own reason for it.
    // Why:      A start that cannot restore the disposition must not go on and hand the tool a state no direct run
    // gives it; the caller prints this error as its own failed start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (previous === SIG_ERR) return osError();
    // ```
    if previous == libc::SIG_ERR {
        return Err(Error::last_os_error());
    }
    // What:     `Ok(())` is the success case of `Result`, carrying nothing.
    // Why:      The disposition is set, and the start below may go on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return Ok(());
}

/// What:
/// `fn as_c_string(bytes: &[u8]) -> Result<CString, Error>` turns bytes into the zero-terminated text the system call
/// takes,
/// or reports why it cannot.
/// Why:
/// Paths,
/// arguments and environment entries all need the same conversion,
/// and each of them may hold no zero byte;
/// a zero byte inside one is reported once,
/// in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function asCString(bytes: Buffer): Buffer {
///   if (bytes.includes(0)) throw new Error('a zero byte cannot be inside a path, an argument or an environment entry');
///   return Buffer.concat([bytes, Buffer.from([0])]);
/// }
/// ```
fn as_c_string(bytes: &[u8]) -> Result<CString, Error> {
    // What:     `CString::new(...)` copies the bytes and appends the zero, and answers `Err` for a zero inside them.
    // Why:      The `Result` is what a caller chooses between: the text, or one sentence about the bytes.
    return match CString::new(bytes) {
        Ok(text) => Ok(text),
        Err(_) => Err(Error::other(
            "a path, an argument or an environment entry holds a zero byte, which no start can pass on",
        )),
    };
}

/// What:
/// `fn environment_entry(name: &OsStr, value: &OsStr) -> Vec<u8>` builds one `NAME=value` entry as the bytes the
/// system call takes before they are zero-terminated.
/// Why:
/// The added marker and every inherited variable have the same shape,
/// and one function keeps that shape in one place;
/// it takes bytes and not text because an environment value need not be valid UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environmentEntry = (name: Buffer, value: Buffer) => Buffer.concat([name, Buffer.from('='), value]);
/// ```
fn environment_entry(
    name: &OsStr,
    value: &OsStr,
) -> Vec<u8> {
    let mut entry: Vec<u8> = name.as_bytes().to_vec();
    // What:     `b'='` is the one byte that separates a variable's name from its value, and `extend_from_slice`
    // appends the value's bytes after it.
    // Why:      That is the shape an environment entry has, and the caller turns the pair into the one text the call
    // takes.
    entry.push(b'=');
    entry.extend_from_slice(value.as_bytes());
    return entry;
}
