//! What:
//! What a refused start gives its callers:
//! the one line `pnpm-shadow` prints,
//! and the error a caller that reports a start it could not make hands on.
//! Why:
//! A person sees only this line,
//! and a refusal comes in two shapes:
//! the system's own answer for a program that could not be opened,
//! and the sentence naming the shadow a program is or leads to.
//! Both name the program once and say what was found,
//! so the words live in one place that a test can read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function describeRefusedStart(program: string, cause: string): string
//! export function describeFailedStart(program: string, error: Error): string
//! export function intoError(refusal: VetRefusal): Error
//! ```

/// Imports the file-system module,
/// which opens a program the check accepted so its first line can be read.
/// Why:
/// The kernel's `ENOENT` names neither of the two files it can be about,
/// and only the program's own first line says which one is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;
/// Imports `Read`,
/// the trait that adds `take` and `read_to_end` to a file.
/// Why:
/// The first line is read through a bound,
/// never to the end of a file whose length the shadow does not control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node reads with `fs.readSync` and an explicit length.
/// ```
use std::io::Read;
/// Imports the error type a caller that reports a failed start hands on,
/// and the family of failure the sentence is chosen by.
/// Why:
/// A `NotFound` answer is the one that has two causes,
/// and every other kind already names its own cause in the system's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Error, ErrorKind } from 'node:fs';
/// ```
use std::io::{
    Error,
    ErrorKind,
};
/// Imports the trait that adds `mode` to a file's permissions,
/// which is where the execute bits of a program are read.
/// Why:
/// The sentence says the file is executable,
/// and that claim is read from the mode rather than assumed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // chmodSync's counterpart: `fs.statSync(path).mode & 0o111`.
/// ```
use std::os::unix::fs::PermissionsExt;
/// Imports the borrowed path type.
use std::path::Path;

/// Imports the two shapes a refusal comes in.
use crate::shadow_identity::VetRefusal;

/// What:
/// `pub fn describe_refused_start(program: &Path, cause: &str) -> String` builds the line the shadow prints
/// for a program it did not start.
/// Why:
/// The start check (`vet`) and a start the system refused both end in this line,
/// so a reader of one message reads them all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function describeRefusedStart(program: string, cause: string): string {
///   return `pnpm-shadow: could not start ${program}: ${cause}`;
/// }
/// ```
pub fn describe_refused_start(
    program: &Path,
    cause: &str,
) -> String {
    return format!(
        "pnpm-shadow: could not start {}: {cause}",
        program.display()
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
/// Measured 2026-12-06:
/// the same script answered `ENOENT` with first lines of 51,
/// 512,
/// 560 and 600 bytes
/// naming an interpreter nothing answers on,
/// a 610-byte first line naming `/bin/sh` started,
/// and a 615-byte one answered `ENOEXEC`.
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
/// The sentence of issue 6753 says the file is executable,
/// and the mode is where that is true or not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXECUTE_BITS = 0o111;
/// ```
const EXECUTE_BITS: u32 = 0o111;

/// What:
/// `fn the_program_is_there_and_executable(program: &Path) -> bool` answers whether a file stands at the path and
/// carries an execute bit.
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
fn the_program_is_there_and_executable(program: &Path) -> bool {
    // What:     `fs::metadata(program)` asks the file system what stands at the path, answering a record of the file
    //           or the system's own error; the `Ok(found)` arm keeps the record.
    // Why:      The record is where the mode is, and a path the system will not describe is a path whose file the line
    // cannot claim exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let metadata: Stats;
    // try { metadata = statSync(program); } catch { return false; }
    // ```
    let metadata: fs::Metadata = match fs::metadata(program) {
        Ok(found) => found,
        // What:     The error is dropped on purpose: every reason this call has (the file is gone, a link leads
        //           nowhere, a folder on the way denies the look) leaves the same answer here, and the caller then
        //           prints the system's own sentence for the start.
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
    // Why:      A folder named `pnpm` answers `EACCES` or `ENOENT` in a shape of its own, and the sentence about an
    // interpreter would be a guess there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!metadata.isFile()) return false;
    // ```
    if !metadata.is_file() {
        return false;
    }
    // What:     `metadata.permissions().mode() & EXECUTE_BITS != 0` reads the mode and asks whether any execute bit is
    // set; `&` is the bitwise "and", and the comparison is written out so the answer is plainly a boolean.
    // Why:      The line claims the file is executable, and this is the reading that makes the claim true.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (metadata.permissions().mode() & EXECUTE_BITS) !== 0;
    // ```
    return metadata.permissions().mode() & EXECUTE_BITS != 0;
}

/// What:
/// `fn script_interpreter_line(program: &Path) -> std::io::Result<Option<String>>` reads the start of a file
/// and answers its first line when that line is a script's interpreter line.
/// Why:
/// The two causes of one `ENOENT` are told apart by what the file holds:
/// a first line beginning `#!` names an interpreter or loader of its own,
/// a file with no such line is a compiled program whose loader the kernel looked for.
/// `std::io::Result<Option<String>>` answers three states in one value:
/// `Ok(Some(line))` is a script and its line,
/// `Ok(None)` is a file that is no script,
/// and `Err(error)` is a file this call could not read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scriptInterpreterLine(program: string): string | undefined  // throws when the file cannot be read
/// ```
fn script_interpreter_line(program: &Path) -> std::io::Result<Option<String>> {
    let file: fs::File = fs::File::open(program)?;
    // What:     `Vec::new()` starts an empty growable list of bytes, which the read below fills.
    // Why:      The bytes of the first line are held here before they are read as text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes: Buffer = Buffer.alloc(0);
    // ```
    let mut bytes: Vec<u8> = Vec::new();
    // What:     `file.take(FIRST_LINE_BYTES as u64)` lends the file as a reader that stops after that many bytes,
    // and `.read_to_end(&mut bytes)?` reads until the stop or the end of the file into the list.
    // Why:      A read bounded this way is the same one for a script of one line and a program of a megabyte,
    // and `?` hands a read failure to the caller unchanged, kind and all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // bytes = fs.readSync(file, FIRST_LINE_BYTES);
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
    // What:     `&bytes[..end]` lends the bytes before the newline, which is the first line.
    // Why:      Only that line can name an interpreter.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstLine: Buffer = bytes.subarray(0, end);
    // ```
    let first_line: &[u8] = &bytes[..end];
    // What:     `String::from_utf8_lossy(first_line)` reads those bytes as text, putting a marker where a byte is not
    // valid text, and `.to_string()` copies the value into text this function owns.
    // Why:      The line is printed, so it has to be text, and a program's bytes need not be.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text: string = firstLine.toString('utf8');  // replacement characters where bytes are not utf8
    // ```
    let text: String = String::from_utf8_lossy(first_line).to_string();
    // What:     `.starts_with("#!")` asks whether the line begins with the two characters a script's interpreter line
    // begins with.
    // Why:      That pair is the whole difference between a script and a compiled program here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!text.startsWith('#!')) return undefined;
    // ```
    if !text.starts_with("#!") {
        // What:     `Ok(None)` is the answer "this file is no script", in the present case of `Result` and the absent
        // case of `Option`; there is no trailing `;`, so it is the return value of this arm.
        // Why:      The caller then says a compiled program's loader is what is missing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return Ok(None);
    }
    // What:     `Ok(Some(text))` wraps the script's first line in the present case of `Option`, and that in the
    // success case of `Result`; with no trailing `;` it is this function's return value.
    // Why:      The caller quotes the line, which is the text the person has to change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text;
    // ```
    return Ok(Some(text));
}

/// What:
/// `pub fn describe_failed_start(program: &Path, error: &Error) -> String` is the line for a start the system itself refused,
/// chosen by the error's kind and by what the program holds.
/// Why:
/// The kernel answers `ENOENT` both for a file that is not there and for a file whose interpreter or loader is not there,
/// so the sentence the system gives cannot be printed as it is:
/// the line has to say which of the two it found and what repairs it.
/// The kind is the check's own answer,
/// kept whole by `into_error`,
/// and it is read here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function describeFailedStart(program: string, error: Error): string {
///   if (error.kind !== 'not-found') return describeRefusedStart(program, String(error));
///   switch (scriptInterpreterLine(program)) { /* not-found: gone; other: unreadable; some: script; none: compiled */ }
/// }
/// ```
pub fn describe_failed_start(
    program: &Path,
    error: &Error,
) -> String {
    // What:     `error.kind() != ErrorKind::NotFound` asks whether this failure is anything but the system's
    //           "no such file or directory"; every other kind already says what it is.
    // Why:      `Permission denied` and `Exec format error` are true of the file the person is looking at,
    // and only `NotFound` is the answer whose cause the line has to work out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (error.kind !== 'not-found') return describeRefusedStart(program, String(error));
    // ```
    if error.kind() != ErrorKind::NotFound {
        return describe_refused_start(program, &error.to_string());
    }
    // What:     `the_program_is_there_and_executable(program)` asks the file system what stands at the path now; the
    //           `!` in front of it means this arm runs for a file that is gone or is not a program anybody could run.
    // Why:      That is the case the system's own sentence is true of, and it is the case a start must still report
    // as `No such file or directory` (issue 6753's second control).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!theProgramIsThereAndExecutable(program)) return describeRefusedStart(program, String(error));
    // ```
    if !the_program_is_there_and_executable(program) {
        return describe_refused_start(program, &error.to_string());
    }
    // What:     `let cause: String = match script_interpreter_line(program) { ... }` takes that answer apart by its
    //           cases and binds the sentence one of them answers; a match arm's value is an expression, so no arm
    //           needs a `return` of its own.
    // Why:      One sentence is chosen from four states, and the single `return` below builds the line's shape once,
    // so the program is named in one format string and no arm can print a line without it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let cause: string;
    // try { const line = scriptInterpreterLine(program); cause = line === undefined ? loaderSentence : scriptSentence(line); }
    // catch (read) { cause = read.kind === 'not-found' ? String(error) : unreadableSentence(read); }
    // ```
    let cause: String = match script_interpreter_line(program) {
        // What:     A read failure of the kind `NotFound` means the file went between the probe above and this read,
        // so nothing is there to name and the arm answers the system's own text.
        // Why:      The system's own sentence is true of a file that is not there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // catch (read) { if (read.kind === 'not-found') cause = String(error); }
        // ```
        Err(read) if read.kind() == ErrorKind::NotFound => error.to_string(),
        // What:     Every other read failure is a file that is there and cannot be read, so the arm answers a
        // sentence about a mode instead of about an interpreter.
        // Why:      The mode is the repair, and the system's own answer for the read is the evidence for it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // catch (read) { cause = `the file exists and is executable, but what it needs cannot be named: reading its first line answered ${read}, ...`; }
        // ```
        Err(read) => format!(
            "the file exists and is executable, but what it needs cannot be named: reading its first line answered {read}, so give it a mode that allows reading (`chmod +r`) and run the command again"
        ),
        // What:     `Ok(Some(line))` is a script, and `line` is the text of its first line, which is what names the
        // interpreter nothing answers on; `{line:?}` writes that text the way a path is written beside it, escaped and
        // between quotes, so a line holding a control character stays one line.
        // Why:      The person repairs it by naming an interpreter that is there, or by replacing the file with a
        // program this machine can run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // cause = `the file exists and is executable, but the interpreter its first line names is not there: its first line is ${JSON.stringify(line)}, ...`;
        // ```
        Ok(Some(line)) => format!(
            "the file exists and is executable, but the interpreter its first line names is not there: its first line is {line:?}, so name an interpreter that is there on that line, or replace the file with a program this machine can run"
        ),
        // What:     `Ok(None)` is an executable that is no script: a compiled program, which the kernel starts through
        // the loader written inside it.
        // Why:      A loader that is not there answers the same `ENOENT`, and the repair is a build for this machine
        // or the loader the program was built against.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // cause = 'the file exists and is executable, but the loader it was built to need is not there, ...';
        // ```
        Ok(None) => String::from(
            "the file exists and is executable, but the loader it was built to need is not there, so the kernel would not start it: use a build of the program made for this machine, or install the loader it was built against",
        ),
    };
    return describe_refused_start(program, &cause);
}

/// What:
/// `pub fn into_error(refusal: VetRefusal) -> Error` turns the start check's refusal into the error a caller reports.
/// Why:
/// The two shapes stay apart on the way:
/// a program that could not be opened keeps the system's error and its kind
/// (a program that is gone answers `NotFound`),
/// and a shadow's sentence travels as an error whose kind claims nothing.
/// The kind is what the start's line is chosen by:
/// `describe_failed_start` reads `NotFound` as the answer whose cause it has to work out (issue 6753).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function intoError(refusal: VetRefusal): Error
/// ```
pub fn into_error(refusal: VetRefusal) -> Error {
    return match refusal {
        // What:     `VetRefusal::NotOpened { error }` is the system's own answer, kind and text together.
        // Why:      Handed on as it is, so the caller reads what the system said.
        VetRefusal::NotOpened {
            error,
        } => error,
        // What:     `VetRefusal::LeadsToShadow { sentence }` is the sentence naming the shadow the file is or leads to.
        // Why:      `Error::other` carries the sentence and says nothing about a cause it cannot know.
        VetRefusal::LeadsToShadow {
            sentence,
        } => Error::other(sentence),
    };
}
