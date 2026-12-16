//! What:
//! The start that replaces this shadow with the program the search chose:
//! the kernel's own `execve`,
//! the argument list and the environment that call reads,
//! and the error it answers for a start that did not happen.
//! Why:
//! `Command::exec` reaches the kernel through `execvp`,
//! which answers a file whose bytes are no recognised program by running it with `/bin/sh`,
//! so an empty `pnpm` of mode `0755` was run by the shell and ended `0` (issue 6759).
//! `execve` keeps the kernel's own answer,
//! so a file it will not start is refused with status `126` at both start sites.
//! The two lists that call reads are built here,
//! because a `Command` keeps its own environment changes to itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function execThroughTheKernel(vetted: Vetted, args: Buffer[], command: Command): Error;
//! ```

/// Imports the process-environment module,
/// which answers the variables this process inherited.
/// Why:
/// The program is started with this process's own environment plus the two variables the start adds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `process.env` is the inherited environment.
/// ```
use std::env;
/// Imports the NUL-terminated buffer the kernel's start call reads,
/// the borrowed operating-system text type,
/// and the owned one.
/// Why:
/// The call takes bare pointers to NUL-terminated bytes,
/// and every word this file hands it is built from bytes that need not be valid UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Buffer } from 'node:buffer';
/// ```
use std::ffi::{
    CString,
    OsStr,
    OsString,
};
/// Imports `as_bytes` on `OsStr` and `from_vec` on `OsString`.
/// Why:
/// A path,
/// an argument and a variable reach the system call as bytes,
/// never as text with a text encoding chosen for them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: Node cannot hand raw bytes to a system call.
/// ```
use std::os::unix::ffi::{
    OsStrExt,
    OsStringExt,
};
/// Imports the command type whose environment changes this file applies.
/// Why:
/// The guard value and the arrival marker are written into a command at the call site,
/// so the environment is read from that same command rather than rebuilt here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command } from 'node:child_process';
/// ```
use std::process::Command;

/// Imports the checked program,
/// which answers the path the kernel is given and the name the program is started under.
/// Why:
/// The start has to use the path the check chose and the name the caller typed,
/// or the file opened for the check and the file that starts would be two different questions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Vetted } from './shadow_identity';
/// ```
use crate::shadow_identity::Vetted;

/// What:
/// `fn the_text_the_system_call_takes(text: &OsStr) -> Result<CString, Error>` copies one path,
/// one argument or one environment variable into the NUL-terminated buffer
/// that the kernel's own start call reads.
/// Why:
/// That call takes bare pointers and no length,
/// so each text has to end where its own buffer ends.
/// A word holding a NUL byte cannot be a path,
/// an argument or a variable,
/// because every one of them already ends at a NUL,
/// so the byte is answered with this function's own error rather than with a buffer cut short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theTextTheSystemCallTakes = (text: Buffer): Buffer => { if (text.includes(0)) throw new Error('a NUL byte ends a word'); return Buffer.concat([text, Buffer.from([0])]); };
/// ```
fn the_text_the_system_call_takes(text: &OsStr) -> Result<CString, std::io::Error> {
    // What:     `text.as_bytes()` lends the word's exact bytes, and `CString::new(...)` copies them with a NUL appended,
    //           answering `Err` only when the bytes already hold one.
    // Why:      A path or an argument that is not valid UTF-8 passes through unchanged,
    //           and the copy is what the call below points at.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nulTerminated = Buffer.concat([Buffer.from(text), Buffer.from([0])]);
    // ```
    let nul_terminated: Result<CString, std::ffi::NulError> = CString::new(text.as_bytes());
    return match nul_terminated {
        Ok(buffer) => Ok(buffer),
        Err(_) => Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "the text holds a NUL byte, which no path, argument or environment variable can",
        )),
    };
}

/// What:
/// `fn the_variables_the_program_is_given(command: &Command) -> Vec<OsString>` is the whole environment the program is
/// started with:
/// every variable this process inherited,
/// with the command's own changes applied over them,
/// each written as `name=value`.
/// Why:
/// The kernel's own start call takes no environment object,
/// only a list of such texts,
/// and the guard value and the arrival marker this start adds live in the command's own changes.
/// A variable the command removes is left out of the list,
/// and the list begins with this process's own environment,
/// which is the one the command would have handed a child:
/// the command this start site builds never clears its environment,
/// and the standard library has no reader for that flag,
/// so the two lists are the same one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theVariablesTheProgramIsGiven = (command: Command): Buffer[] => { const held = new Map(process.env); for (const [name, value] of command.envs) value === undefined ? held.delete(name) : held.set(name, value); return [...held].map(([name, value]) => Buffer.from(`${name}=${value}`)); };
/// ```
fn the_variables_the_program_is_given(command: &Command) -> Vec<OsString> {
    // What:     `Vec::new()` starts an empty growable list of pairs: a variable's name and its value, both owned so
    //           the list can outlive the environment it was read from.
    // Why:      The command's changes are applied by name, and a name can be held once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const variables: [string, string][] = [];
    // ```
    let mut variables: Vec<(OsString, OsString)> = Vec::new();
    for (name, value) in env::vars_os() {
        variables.push((name, value));
    }
    // What:     `command.get_envs()` answers the changes the command carries, each as a name and either the value it sets
    //           or `None` for a variable it removes.
    // Why:      The guard value and the arrival marker are written into the command, and this is the only list that holds
    //           them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [name, value] of command.getEnvs()) { /* replace or remove by name */ }
    // ```
    for (name, value) in command.get_envs() {
        // What:     `Vec::with_capacity` makes a growable list with room for one pair per held variable,
        //           `Vec::new` is its sibling that starts with no room,
        //           and `Vec<(OsString, OsString)>` is the owned pair list with `&[(OsString, OsString)]` as its borrowed view.
        // Why:      The list is rebuilt without the old pair of this name so a variable this process inherited is replaced
        //           rather than handed to the program twice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const kept: [string, string][] = [];
        // ```
        let mut kept: Vec<(OsString, OsString)> = Vec::with_capacity(variables.len());
        // What: `variables.drain(..)` moves every pair out of the old list one at a time, leaving it empty;
        //       `held.as_os_str() != name` compares the names, never the values.
        // Why: the pairs that remain keep their order, and a program that meets one name twice reads whichever the
        //      system keeps, which is not this shadow's choice.
        for (held, held_value) in variables.drain(..) {
            if held.as_os_str() != name {
                kept.push((held, held_value));
            }
        }
        variables = kept;
        if let Some(given) = value {
            variables.push((name.to_os_string(), given.to_os_string()));
        }
    }
    // What:     `Vec::with_capacity(...)` makes the list of finished texts as long as the pairs, so no growth is needed.
    // Why:      One text is built per pair, and the count is known before the loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries: Buffer[] = [];
    // ```
    let mut entries: Vec<OsString> = Vec::with_capacity(variables.len());
    for (name, value) in variables {
        // What: `into_vec()` takes the name's bytes over, `push(b'=')` writes the separator, and `extend_from_slice`
        //       appends the value's bytes.
        // Why: `name=value` is the one shape the kernel reads an environment list in, and building it from bytes keeps a
        //      name or a value that is not valid UTF-8 whole.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // entries.push(Buffer.concat([Buffer.from(name), Buffer.from('='), Buffer.from(value)]));
        // ```
        let mut bytes: Vec<u8> = name.into_vec();
        bytes.push(b'=');
        bytes.extend_from_slice(value.as_os_str().as_bytes());
        entries.push(OsString::from_vec(bytes));
    }
    return entries;
}

/// What:
/// `fn the_pointers_to(buffers: &[CString]) -> Vec<*const libc::c_char>` is the list of pointers the kernel's start call
/// reads,
/// ending in the null pointer that closes it.
/// Why:
/// The call is given no length with either list,
/// so the last pointer is what tells it where the words stop.
/// The buffers themselves outlive these pointers,
/// because the caller keeps them until the call is made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const thePointersTo = (buffers: Buffer[]): Buffer[] => [...buffers, null];
/// ```
fn the_pointers_to(buffers: &[CString]) -> Vec<*const libc::c_char> {
    // What:     The list starts with room for one pointer more than it has buffers, which is the null pointer.
    // Why:      One push per buffer and one for the end writes it without growing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pointers = new Array(buffers.length + 1);
    // ```
    let mut pointers: Vec<*const libc::c_char> = Vec::with_capacity(buffers.len() + 1);
    for buffer in buffers {
        pointers.push(buffer.as_ptr());
    }
    pointers.push(std::ptr::null());
    return pointers;
}

/// What:
/// `pub(crate) fn exec_through_the_kernel(vetted: &Vetted, arguments: &[OsString], command: &Command) -> Error` replaces
/// this process with the program that was checked,
/// and answers the error for every start that did not happen.
/// Why:
/// `Command::exec` reaches the kernel through `execvp`,
/// which answers a file whose bytes are no recognised program by running it with `/bin/sh`,
/// so an empty `pnpm` of mode `0755` was run by the shell and ended `0` (issue 6759).
/// `execve` is the call that keeps the kernel's own answer,
/// and the three lists below are all it needs.
/// The environment is taken from the command,
/// so the guard value and the arrival marker still reach the program,
/// and the program is started through the path the check chose.
/// `SIGPIPE` is put back to its default first,
/// which is what `Command::exec` does for the same start:
/// this runtime ignores that signal,
/// and a program started with it still ignored would answer a closed pipe with an error instead of dying the way a shell
/// command does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const execThroughTheKernel = (vetted: Vetted, args: Buffer[], command: Command): Error => { const argv = [vetted.named, ...args].map(nulTerminated); const envp = theVariablesTheProgramIsGiven(command).map(nulTerminated); signal(SIGPIPE, SIG_DFL); execve(vetted.execTarget, [argv, null], [envp, null]); return lastOsError(); };
/// ```
pub(crate) fn exec_through_the_kernel(
    vetted: &Vetted,
    arguments: &[OsString],
    command: &Command,
) -> std::io::Error {
    // What:     `vetted.exec_target()` is the path the kernel is given: the start's own link named `pnpm` for a compiled
    //           program, and the path the search found for everything else.
    // Why:      The check kept the file open, and this path is what points at that same file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program: Buffer = vetted.execTarget;
    // ```
    let program: OsString = vetted.exec_target();
    // What:     `words` holds what the program reads as its arguments: the name this shadow was started under first,
    //           then the caller's own words unchanged.
    // Why:      `argv[0]` is that name, so the program's own messages name it the way the caller typed it (issue 6779).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words: Buffer[] = [vetted.named, ...args];
    // ```
    let mut words: Vec<OsString> = Vec::with_capacity(arguments.len() + 1);
    words.push(vetted.named().as_os_str().to_os_string());
    words.extend(arguments.iter().cloned());
    let program_text: CString = match the_text_the_system_call_takes(program.as_os_str()) {
        Ok(text) => text,
        Err(error) => return error,
    };
    let mut word_texts: Vec<CString> = Vec::with_capacity(words.len());
    for word in &words {
        match the_text_the_system_call_takes(word.as_os_str()) {
            Ok(text) => word_texts.push(text),
            Err(error) => return error,
        }
    }
    let variables: Vec<OsString> = the_variables_the_program_is_given(command);
    let mut variable_texts: Vec<CString> = Vec::with_capacity(variables.len());
    for variable in &variables {
        match the_text_the_system_call_takes(variable.as_os_str()) {
            Ok(text) => variable_texts.push(text),
            Err(error) => return error,
        }
    }
    let word_pointers: Vec<*const libc::c_char> = the_pointers_to(&word_texts);
    let variable_pointers: Vec<*const libc::c_char> = the_pointers_to(&variable_texts);
    // What:     `libc::signal(libc::SIGPIPE, libc::SIG_DFL)` puts the signal's default back, and its answer is dropped
    //           on purpose.
    // Why:      A program started with this runtime's own disposition would treat a closed pipe as an error it reports,
    //           which no shell command does.
    // SAFETY:   the call takes a signal number and a handler, and touches no memory this file owns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.removeAllListeners('SIGPIPE');
    // ```
    let _ = unsafe { libc::signal(libc::SIGPIPE, libc::SIG_DFL) };
    // What:     `libc::execve(...)` replaces this process image with the program and answers only when it did not happen.
    // Why:      This is the kernel's own call, so `ENOEXEC` comes back to this process as `Exec format error` instead of
    //           being answered with a shell.
    // SAFETY:   all three pointers name lists of NUL-terminated buffers this file owns, live until the call ends,
    //           and each list ends in the null pointer the call reads as the end of the list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // execve(program, wordPointers, variablePointers);
    // ```
    unsafe {
        libc::execve(
            program_text.as_ptr(),
            word_pointers.as_ptr(),
            variable_pointers.as_ptr(),
        );
    }
    // What:     `std::io::Error::last_os_error()` reads the answer the kernel left behind for the call above.
    // Why:      The call has no return value of its own, so its error is the only thing it can say, kind and text
    //           together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return lastOsError();
    // ```
    return std::io::Error::last_os_error();
}
