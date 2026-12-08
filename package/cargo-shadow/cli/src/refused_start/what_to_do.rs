//! What:
//! The repair a refused start prints for each state the kernel answers,
//! one arm per state:
//! a program that went,
//! a script whose interpreter is not there,
//! a compiled program whose loader is not there,
//! a mode that forbids the start,
//! a file another process holds open for writing,
//! a file this program may not read,
//! and any other answer of the system.
//! Why:
//! The kernel answers `No such file or directory` for a program that went and for a program whose interpreter or
//! loader is not there,
//! and the first line of the print names the program file in all three,
//! which exists in two of them.
//! Only the file's own first line says which of the three it is,
//! so the reading of that line lives beside the sentences that use it.
//! Split out of `refused_start.rs`,
//! which puts the repair and the status part together for both shapes a refusal comes in,
//! to keep that file under the code-line limit;
//! the parent module calls these arms,
//! so the print a person reads is the same one it was.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // refused_start/what_to_do.ts
//! export function theWhatToDoAfterTheSystemRefused(program: string, error: Error): string
//! ```

/// Imports the file-system module,
/// which opens a program the kernel would not start so its first line can be read,
/// and describes the file the lookup chose.
/// Why:
/// The kernel's `ENOENT` names neither of the two files it can be about,
/// and only the program's own first line says which one is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;

/// Imports the error the kernel's own refusal arrives as,
/// its family of failure,
/// and `Read`,
/// the trait that adds `take` and `read_to_end` to a file.
/// Why:
/// The family of failure chooses the sentence,
/// and the first line is read through a bound,
/// never to the end of a file whose length this program does not control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Error, ErrorKind } from 'node:fs';
/// ```
use std::io::{
    Error,
    ErrorKind,
    Read,
};

/// Imports the trait that adds `mode` to a file's permissions,
/// which is where the execute bits of a program are read.
/// Why:
/// The sentence for a script says the file is executable,
/// and that claim is read from the mode rather than assumed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // chmodSync's counterpart: `fs.statSync(path).mode & 0o111`.
/// ```
use std::os::unix::fs::PermissionsExt;

/// Imports the borrowed path type.
/// Why:
/// Every sentence here names the program the lookup chose,
/// lent by the caller for the moment the text is built
/// (`PathBuf` is the sibling that owns a path,
/// and nothing here keeps one).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A path is a string: no import.
/// ```
use std::path::Path;

/// Imports the name of the tool this program stands in for.
/// Why:
/// The repair for a program that went names the tool a person installs,
/// and one spelling of that name keeps the sentence true of `cargo`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SHADOWED_NAME } from './constants';
/// ```
use crate::constants::SHADOWED_NAME;

/// What:
/// `pub(super) fn the_what_to_do_after_the_system_refused(program: &Path, error: &Error) -> String` is the repair for a
/// start the kernel refused.
/// Why:
/// The kernel's answer chooses the state,
/// and one of its families carries two states:
/// `No such file or directory` is a file that went and a file whose interpreter or loader is not there,
/// and only the program's own bytes tell them apart.
/// `pub(super)` because the parent module prints it and nothing else may choose these words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWhatToDoAfterTheSystemRefused(program: string, error: Error): string {
///   switch (error.kind) {
///     case 'not-found': return theWhatToDoWhenTheKernelFoundNothing(program);
///     case 'permission-denied': return mode();
///     case 'executable-file-busy': return busy();
///     default: return theWhatToDoAboutASystemAnswer();
///   }
/// }
/// ```
pub(super) fn the_what_to_do_after_the_system_refused(
    program: &Path,
    error: &Error,
) -> String {
    // What:     `match error.kind()` chooses the arm by the system's own family of failure.
    // Why:      `Permission denied` is a mode, `Text file busy` is a write that ends, and `NotFound` is the answer
    //           whose cause has to be worked out from the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (error.kind) { case 'not-found': ... case 'permission-denied': ... case 'executable-file-busy': ... default: ... }
    // ```
    return match error.kind() {
        // What:     `ErrorKind::NotFound` covers a program that went and a program whose interpreter or loader is not
        //           there, so the file itself is asked which one this is.
        // Why:      The three states are repaired by three different commands.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'not-found': return theWhatToDoWhenTheKernelFoundNothing(program);
        // ```
        ErrorKind::NotFound => the_what_to_do_when_the_kernel_found_nothing(program),
        // What:     `ErrorKind::PermissionDenied` is the system refusing this account the right to start the file.
        // Why:      A mode, a folder on the way, a script's interpreter and a `noexec` file system all answer it,
        //           and the sentence names each of the four and its repair.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'permission-denied': return `check what this account may run: ...`;
        // ```
        ErrorKind::PermissionDenied => format!(
            "check what this account may run: the file's own mode (`ls -l` on {}), every folder on the way to it, and, when it is a script, the interpreter its first line names; give whichever denies this account a mode that allows it (`chmod u+x` on that file when it is yours), and check that the file system it sits on is not mounted `noexec`, which refuses every program on it; then run the command again",
            program.display()
        ),
        // What:     `ErrorKind::ExecutableFileBusy` is a file another process holds open for writing.
        // Why:      That write ends, so the arm says to wait for it and names the tool that shows who holds it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'executable-file-busy': return `wait for the write that holds it open to finish, ...`;
        // ```
        ErrorKind::ExecutableFileBusy => format!(
            "wait for the write that holds it open to finish, which is what an install or an upgrade writing that file does (`lsof` on {} names the process holding it open), then run the command again",
            program.display()
        ),
        // What:     Every other kind is a fault this crate has no sentence of its own for, so the repair names what the
        //           system's own words say.
        // Why:      A made-up cause would be a guess.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // default: return theWhatToDoAboutASystemAnswer();
        // ```
        _ => the_what_to_do_about_a_system_answer(),
    };
}

/// What:
/// `pub(super) fn the_what_to_do_when_the_kernel_found_nothing(program: &Path) -> String` is the repair for the kernel's
/// `ENOENT`,
/// which names neither of the two files it can be about.
/// Why:
/// The file a person can see may be the one that is gone,
/// or it may be there with an interpreter or loader that is not,
/// and only its own bytes say which;
/// each of those states is repaired by a different command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWhatToDoWhenTheKernelFoundNothing(program: string): string {
///   if (!theProgramIsThereAndExecutable(program)) return gone();
///   const first = theFirstLineOf(program);
///   if (first instanceof Error) return first.kind === 'not-found' ? gone() : unreadable(first);
///   const line = bufferToString(first);
///   return line.startsWith('#!') ? interpreter(theInterpreterTheLineNames(line)) : loader();
/// }
/// ```
pub(super) fn the_what_to_do_when_the_kernel_found_nothing(program: &Path) -> String {
    // What:     `the_program_is_there_and_executable(program)` asks the file system what stands at the path now; the
    //           `!` in front of it means this arm runs for a file that is gone or is not a program anybody could run.
    // Why:      That is the case the system's own sentence is true of, and it is the case that needs no further reading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!theProgramIsThereAndExecutable(program)) return gone();
    // ```
    if !the_program_is_there_and_executable(program) {
        return the_what_to_do_when_the_program_is_gone();
    }
    // What:     `let bytes: Vec<u8> = match the_first_line_of(program) { ... }` takes the read's answer apart: the bytes
    //           the file begins with, or the error that read answered.
    // Why:      One sentence is chosen from four states, and the read is the only evidence for three of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = theFirstLineOf(program);
    // if (read instanceof Error) return read.kind === 'not-found' ? gone() : unreadable(read);
    // ```
    let bytes: Vec<u8> = match the_first_line_of(program) {
        // What:     `Ok(read)` keeps the bytes the read answered.
        // Why:      Those bytes are the file's first line, which names what it needs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // keep the bytes
        // ```
        Ok(read) => read,
        // What:     `Err(read)` with `ErrorKind::NotFound` means the file went between the probe above and this read.
        // Why:      The system's own sentence is then true of a file that is not there, and nothing else can be said.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (read.kind === 'not-found') return gone();
        // ```
        Err(read) if read.kind() == ErrorKind::NotFound => {
            return the_what_to_do_when_the_program_is_gone();
        }
        // What:     Every other read failure is a file that is there and this account may not read, so the arm says how
        //           to make the next line name what is missing.
        // Why:      The mode named first only lets the next line say which file is missing, and the install named second
        //           is the repair of the start itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return unreadable(read);
        // ```
        Err(read) => return the_what_to_do_when_the_first_line_cannot_be_read(program, &read),
    };
    // What:     `String::from_utf8_lossy(&bytes)` reads the bytes as text, putting a marker where a byte is not valid
    //           text; the first line is printed from it, so it has to be text, and a program's bytes need not be.
    // Why:      The line is what a person edits, so it is read as text the way a terminal would show it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = bufferToString(bytes); // replacement characters where bytes are not utf8
    // ```
    let first_line: String = String::from_utf8_lossy(&bytes).to_string();
    // What:     `.starts_with("#!")` asks whether the line begins with the two characters a script's interpreter line
    //           begins with.
    // Why:      That pair is the whole difference between a script and a compiled program here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (line.startsWith('#!')) return interpreter(theInterpreterTheLineNames(line));
    // ```
    if first_line.starts_with("#!") {
        // What:     `the_interpreter_the_line_names(&first_line)` is the path the line names, and `{interpreter}` writes it
        //           into the sentence a person acts on.
        // Why:      A person has to change that line or install that interpreter, so the sentence names the file that is
        //           missing rather than the file that is there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `the file exists and is executable, and the first line it holds names the interpreter ${interpreter}, ...`;
        // ```
        let interpreter: String = the_interpreter_the_line_names(&first_line);
        return format!(
            "the file exists and is executable, and the first line it holds names the interpreter {interpreter}, which is not there: name an interpreter that is there on that line, or replace the file with a program this machine can run, then run the command again"
        );
    }
    // What:     A file with no interpreter line is a compiled program, which the kernel starts through the loader written
    //           inside it, so this sentence says the loader is what is missing.
    // Why:      A loader that is not there answers the same `ENOENT` as an interpreter that is, and the repair is a build
    //           for this machine or the loader the program was built against.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'the file exists and is executable and is a compiled program, so the loader it was built to need is not there: ...';
    // ```
    return String::from(
        "the file exists and is executable and is a compiled program, so the loader it was built to need is not there: use a build of the program made for this machine, or install the loader it was built against, then run the command again",
    );
}

/// What:
/// `pub(super) fn the_what_to_do_when_the_program_is_gone() -> String` is the repair for a chosen path nothing stands at
/// any more:
/// a program an install or an upgrade moved,
/// or a folder on the way that is not there.
/// Why:
/// The lookup found the path a moment earlier,
/// so the system's own answer is true and the repair is to run the command again or to put a program back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWhatToDoWhenTheProgramIsGone(): string {
///   return `the lookup found this path a moment ago, so the file, or a folder on the way to it, is not there any more: run the command again, and if this line comes back, install the real \`cargo\` again or put the folder that holds it before this one on PATH`;
/// }
/// ```
pub(super) fn the_what_to_do_when_the_program_is_gone() -> String {
    // What:     The sentence names the two repairs that put a program back and says the command runs again; the path a
    //           person looks at stands in the cause line above it.
    // Why:      A person whose file went has two ways to get it back, and both are named.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `the lookup found this path a moment ago, ...`;
    // ```
    return format!(
        "the lookup found this path a moment ago, so the file, or a folder on the way to it, is not there any more: run the command again, and if this line comes back, install the real `{SHADOWED_NAME}` again or put the folder that holds it before this one on PATH"
    );
}

/// What:
/// `pub(super) fn the_what_to_do_when_the_first_line_cannot_be_read(program: &Path, read: &Error) -> String` is the
/// repair for a file that is there and executable and whose first line this program may not read.
/// Why:
/// The line that names the interpreter or the loader cannot be read,
/// so the first repair is the mode that lets the next diagnosis name it,
/// and the second is the install that writes a whole new copy of the program into place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWhatToDoWhenTheFirstLineCannotBeRead(program: string, read: Error): string {
///   if (read.kind === 'permission-denied') return `give the file a mode this account can read (\`chmod u+r\` on ${program}), ...`;
///   return theWhatToDoAboutASystemAnswer();
/// }
/// ```
pub(super) fn the_what_to_do_when_the_first_line_cannot_be_read(
    program: &Path,
    read: &Error,
) -> String {
    // What:     `match read.kind()` chooses the repair: the mode for a denied read, and the system's own answer for
    //           every other reason.
    // Why:      A `chmod` repairs a mode and nothing else, so a read that failed for another reason is sent elsewhere.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return read.kind === 'permission-denied' ? chmodAdvice : theWhatToDoAboutASystemAnswer();
    // ```
    return match read.kind() {
        // What:     `ErrorKind::PermissionDenied` is the mode that hides the line, and the sentence names it.
        // Why:      Reading the line is what names the interpreter or loader, so a readable copy is the first repair.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'permission-denied': return `give the file a mode this account can read (\`chmod u+r\` on ${program}), ...`;
        // ```
        ErrorKind::PermissionDenied => format!(
            "give the file a mode this account can read (`chmod u+r` on {}), then run the command again so that the line can name the interpreter or loader that is missing, or install the real `{SHADOWED_NAME}` again, which writes a whole new copy of the program into place",
            program.display()
        ),
        // What:     Every other read failure keeps the system's own words, which name what refused.
        // Why:      A descriptor shortage or an input/output error is repaired by freeing or repairing it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // default: return theWhatToDoAboutASystemAnswer();
        // ```
        _ => the_what_to_do_about_a_system_answer(),
    };
}

/// What:
/// `pub(super) fn the_what_to_do_about_a_system_answer() -> String` is the repair for an answer this crate has no
/// sentence of its own for,
/// such as a shortage of open files or an input/output error.
/// Why:
/// The system's own words are the evidence,
/// and a made-up cause would be a guess:
/// the repair names what the answer says and nothing this crate cannot know.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWhatToDoAboutASystemAnswer(): string {
///   return `read the system's answer in the line above: ...`;
/// }
/// ```
pub(super) fn the_what_to_do_about_a_system_answer() -> String {
    // What:     The sentence sends the reader to the first line's own words and names the two faults people meet most.
    // Why:      Every state that reaches here is named by the system and by nothing else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `read the system's answer in the line above, ...`;
    // ```
    return String::from(
        "read the system's answer in the line above: it names what refused, such as too many open files or an input/output error on the file system, and freeing or repairing that is the way out; run the command again afterwards",
    );
}

/// What:
/// `const FIRST_LINE_BYTES: usize = 512;` is how many bytes of a program are read to find its first line
/// (`usize` is the unsigned integer wide enough to address memory on this platform;
/// the siblings `u32` and `u16` would hold this count too,
/// and `usize` is what a read length takes).
/// Why:
/// A first line is a line of a script.
/// The bound keeps a program of any size from being read whole while a person waits for a message.
/// It is short of the longest first line the kernel reads as one,
/// so a first line of 513 to about 612 bytes is quoted cut at 512 bytes with no mark of the cut;
/// nobody has met that,
/// and only the quote's tail is lost,
/// because the interpreter's path stands at the start of the line.
/// A `#!` line longer than the kernel's own buffer is no interpreter line at all,
/// and the start answers `Exec format error` instead of `ENOENT`.
/// Measured 2026-12-06 by the sibling crate:
/// the same script answered `ENOENT` with first lines of 51,
/// 512,
/// 560 and 600 bytes naming an interpreter nothing answers on,
/// a 610-byte first line naming `/bin/sh` started,
/// and a 615-byte one answered `ENOEXEC`
/// (`package/pnpm-shadow/cli/src/refused_start.rs`,
/// the doc of its own `FIRST_LINE_BYTES`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_LINE_BYTES = 512;
/// ```
const FIRST_LINE_BYTES: usize = 512;

/// What:
/// `const EXECUTE_BITS: u32 = 0o111;` is the run of a file's mode that says a user,
/// a group or anybody may run it
/// (`u32` is the mode's own width;
/// the siblings `u16` and `usize` would hold the value,
/// and `mode()` answers `u32`).
/// Why:
/// The sentence for a script says the file is executable,
/// and the mode is where that is true or not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXECUTE_BITS = 0o111;
/// ```
const EXECUTE_BITS: u32 = 0o111;

/// What:
/// `pub(super) fn the_program_is_there_and_executable(program: &Path) -> bool` answers whether a file stands at the path
/// and carries an execute bit.
/// Why:
/// `execve` answers `ENOENT` for a file that is not there and for a file whose interpreter or loader is not there,
/// and this is the whole difference between the two as the file system tells it:
/// only the second is a file a person can open and could run.
/// `fs::metadata` follows a symbolic link,
/// so a link leading nowhere answers the same "not there" the kernel's sentence means.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theProgramIsThereAndExecutable = (program: string): boolean => { const stats = statSync(program); return stats.isFile() && (stats.mode & EXECUTE_BITS) !== 0; };
/// ```
pub(super) fn the_program_is_there_and_executable(program: &Path) -> bool {
    // What:     `fs::metadata(program)` asks the file system what stands at the path, answering a record of the file
    //           or the system's own error; the `Ok(found)` arm keeps the record.
    // Why:      The record is where the mode is, and a path the system will not describe is a path whose file the line
    //           cannot claim exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let metadata: Stats;
    // try { metadata = statSync(program); } catch { return false; }
    // ```
    let metadata: fs::Metadata = match fs::metadata(program) {
        Ok(found) => found,
        // What:     The error is dropped on purpose: every reason this call has (the file is gone, a link leads
        //           nowhere, a folder on the way denies the look) leaves the same answer here, and the caller then prints
        //           the sentence about a file that is not there.
        // Why:      A path the system will not describe cannot support a sentence about a file that is there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // catch { return false; }
        // ```
        Err(_) => return false,
    };
    // What:     `.is_file()` asks whether it is an ordinary file, which is the only thing the kernel starts, and the
    //           binding takes it into `if`.
    // Why:      A folder named `cargo` answers `EACCES` or `ENOENT` in a shape of its own, and the sentence about an
    //           interpreter would be a guess there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!metadata.isFile()) return false;
    // ```
    if !metadata.is_file() {
        return false;
    }
    // What:     `metadata.permissions().mode() & EXECUTE_BITS != 0` reads the mode and asks whether any execute bit is
    //           set; `&` is the bitwise "and", and the comparison is written out so the answer is plainly a boolean.
    // Why:      The line claims the file is executable, and this is the reading that makes the claim true.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (metadata.permissions().mode() & EXECUTE_BITS) !== 0;
    // ```
    return metadata.permissions().mode() & EXECUTE_BITS != 0;
}

/// What:
/// `pub(super) fn the_first_line_of(program: &Path) -> std::io::Result<Vec<u8>>` reads the start of a file and answers
/// the bytes its first line is made of.
/// Why:
/// A script's first line names its interpreter,
/// and a compiled program has no such line;
/// the bytes are the only evidence for which of the two the kernel found nothing for.
/// The answer is bytes and not text because a path's bytes need not be text,
/// and `String` (the sibling of `Vec<u8>`) would lose them before the line's first character is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theFirstLineOf(program: string): Buffer  // throws when the file cannot be read
/// ```
pub(super) fn the_first_line_of(program: &Path) -> std::io::Result<Vec<u8>> {
    // What:     `fs::File::open(program)` opens the file for reading; `?` hands a failure to the caller unchanged, kind
    //           and all.
    // Why:      A file this account may not read is a state of its own, and the kind is what says so.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = openSync(program, 'r');
    // ```
    let file: fs::File = fs::File::open(program)?;
    // What:     `Vec::new()` starts an empty growable list of bytes, which the read below fills.
    // Why:      The bytes of the first line are held here before they are read as text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes: Buffer = Buffer.alloc(0);
    // ```
    let mut bytes: Vec<u8> = Vec::new();
    // What:     `file.take(FIRST_LINE_BYTES as u64)` lends the file as a reader that stops after that many bytes, and
    //           `.read_to_end(&mut bytes)?` reads until the stop or the end of the file into the list.
    // Why:      A read bounded this way is the same one for a script of one line and a program of a megabyte, and `?`
    //           hands a read failure to the caller unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // bytes = readSync(file, FIRST_LINE_BYTES);
    // ```
    file.take(FIRST_LINE_BYTES as u64).read_to_end(&mut bytes)?;
    // What:     `let mut end: usize = bytes.len();` starts the answer at the end of what was read, which is the answer
    //           for a file whose first line runs past the read; `mut` says the loop below may change it.
    // Why:      A file holding no newline has one line, and that line ends where the bytes end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let end: number = bytes.length;
    // ```
    let mut end: usize = bytes.len();
    // What:     `for (index, byte) in bytes.iter().enumerate()` walks every byte with the position it stands at;
    //           `*byte` reads the byte the walk lends, since `byte` is a reference to it.
    // Why:      The first newline is where the first line stops.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [index, byte] of bytes.entries()) {
    // ```
    for (index, byte) in bytes.iter().enumerate() {
        // What:     `*byte == b'\n'` compares the byte with the newline byte; `b'\n'` is one byte written as a byte
        //           literal.
        // Why:      This is the character that ends the first line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (byte === 0x0a) { end = index; break; }
        // ```
        if *byte == b'\n' {
            end = index;
            break;
        }
    }
    // What:     `bytes.truncate(end)` keeps the bytes before the newline and drops the rest.
    // Why:      Only the first line can name an interpreter, and the caller reads it as one line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // bytes = bytes.subarray(0, end);
    // ```
    bytes.truncate(end);
    // What:     `bytes` is this call's answer.
    // Why:      The caller reads the line as text and looks for the characters a script's first line begins with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return bytes;
    // ```
    return Ok(bytes);
}

/// What:
/// `pub(super) fn the_interpreter_the_line_names(first_line: &str) -> String` is the path a script's first line names
/// as its interpreter.
/// Why:
/// That path is the file the kernel found nothing at,
/// so it is the file a person has to put there or point the line at;
/// naming the whole line instead would leave the person to work out which word of it is missing.
/// The kernel's own rule is read here:
/// after `#!` it skips spaces and tabs,
/// and the interpreter's path runs to the next space,
/// tab or the end of the line
/// (`binfmt_script.c`,
/// the argument the line is split into).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theInterpreterTheLineNames(firstLine: string): string {
///   const rest = firstLine.slice(2).replace(/^[ \t]+/, '');
///   const end = rest.search(/[ \t]/);
///   return end === -1 ? rest : rest.slice(0, end);
/// }
/// ```
pub(super) fn the_interpreter_the_line_names(first_line: &str) -> String {
    // What:     `first_line.trim_start_matches("#!")` drops the two characters a script's first line begins with, which
    //           the caller has already read; `.trim_start_matches([' ', '\t'])` drops the spaces and tabs the kernel
    //           skips after them.
    // Why:      What follows is the interpreter's path and at most one argument, and only the path is what is missing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rest = firstLine.slice(2).replace(/^[ \t]+/, '');
    // ```
    let rest: &str = first_line
        .trim_start_matches("#!")
        .trim_start_matches([' ', '\t']);
    // What:     `.find([' ', '\t'])` answers the position of the first space or tab, which is where the path ends.
    // Why:      Everything after it belongs to the one optional argument, which is no file the kernel looks for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const end = rest.search(/[ \t]/);
    // ```
    let end: Option<usize> = rest.find([' ', '\t']);
    // What:     `match end` answers the path itself when there is no space or tab, and the run before the first one when
    //           there is.
    // Why:      A line naming no argument is a path to its end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = end === undefined ? rest : rest.slice(0, end);
    // ```
    let interpreter: &str = match end {
        Some(position) => &rest[..position],
        None => rest,
    };
    // What:     `.to_string()` copies the borrowed slice into text this call owns.
    // Why:      The caller writes it into a sentence that outlives the borrowed line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return path;
    // ```
    return interpreter.to_string();
}
