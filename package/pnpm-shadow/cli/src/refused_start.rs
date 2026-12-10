//! What:
//! What a refused start gives its callers:
//! the three parts `pnpm-shadow` prints,
//! and the error a caller that reports a start it could not make hands on.
//! Why:
//! A person sees only this text,
//! and a refusal comes in two shapes:
//! the system's own answer for a program that could not be opened,
//! and the sentence naming the shadow a program is or leads to.
//! Both name the program once and say what was found,
//! what to do about it,
//! and what the exit status means,
//! so the words live in one place that a test can read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function describeRefusedStart(program: string, refusal: VetRefusal): string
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

/// Imports the exit code every refused start ends with,
/// and the name of the tool the shadow stands in for.
/// Why:
/// The third part of the message says what that number means,
/// and the repair of a refusal names the real tool by the name a person typed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EXEC_FAILED_EXIT_CODE, SHADOWED_NAME } from './constants';
/// ```
use crate::constants::{
    EXEC_FAILED_EXIT_CODE,
    SHADOWED_NAME,
};
/// Imports the two shapes a refusal comes in.
use crate::shadow_identity::VetRefusal;

/// What:
/// `struct CauseAndRemedy` holds the two sentences every refusal is built from:
/// the cause,
/// which says what happened,
/// and the remedy,
/// which says what to do next.
/// Why:
/// The arms of a refusal each answer those two questions,
/// and one function below builds the three printed parts from them,
/// so no arm can print a cause with no repair or a repair with no program named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CauseAndRemedy = { cause: string; remedy: string };
/// ```
struct CauseAndRemedy {
    /// What happened,
    /// in the words of the system or of the check.
    cause: String,
    /// What to do about it.
    remedy: String,
}

/// What:
/// `fn the_words_of_a_program_that_is_gone(error: &Error) -> CauseAndRemedy` is the arm for a path nothing stands at
/// any more:
/// a program an install or an upgrade moved,
/// or a folder on the way that is not there.
/// Why:
/// The search found the path a moment earlier,
/// so the system's own answer is true and the repair is to run the command again or to put a program back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWordsOfAProgramThatIsGone(error: Error): CauseAndRemedy {
///   return {
///     cause: String(error),
///     remedy: 'the search found this path a moment ago, so the file, or a folder on the way to it, is not there any more: run the command again, and if this line comes back, install the real `pnpm` again or put the folder that holds it before this one on PATH',
///   };
/// }
/// ```
fn the_words_of_a_program_that_is_gone(error: &Error) -> CauseAndRemedy {
    return CauseAndRemedy {
        cause: error.to_string(),
        remedy: format!(
            "the search found this path a moment ago, so the file, or a folder on the way to it, is not there any more: run the command again, and if this line comes back, install the real `{SHADOWED_NAME}` again or put the folder that holds it before this one on PATH"
        ),
    };
}

/// What:
/// `fn the_words_of_a_fault_no_arm_names(program: &Path, error: &Error) -> CauseAndRemedy` is the arm for every answer
/// this crate has no sentence of its own for,
/// such as a shortage of open files or an input/output error.
/// Why:
/// The system's own words are the evidence,
/// and a made-up cause would be a guess:
/// the repair names what the answer says and nothing this crate cannot know.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWordsOfAFaultNoArmNames(program: string, error: Error): CauseAndRemedy {
///   return {
///     cause: String(error),
///     remedy: `read the system's answer above: it names what refused, such as too many open files or an input/output error on the file system that holds \`${program}\`, and freeing or repairing that is the way out; run the command again afterwards`,
///   };
/// }
/// ```
fn the_words_of_a_fault_no_arm_names(
    program: &Path,
    error: &Error,
) -> CauseAndRemedy {
    return CauseAndRemedy {
        cause: error.to_string(),
        remedy: what_to_do_about_a_system_answer(program),
    };
}

/// What:
/// `fn what_to_do_about_a_system_answer(program: &Path) -> String` is the repair for an answer this crate has no
/// sentence of its own for.
/// Why:
/// Two arms meet such an answer,
/// a failed start and a first line that could not be read,
/// and the repair is the same for both:
/// the sentence above names what refused,
/// and repairing that is the way out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatToDoAboutASystemAnswer(program: string): string {
///   return `read the system's answer above: it names what refused, such as too many open files or an input/output error on the file system that holds \`${program}\`, and freeing or repairing that is the way out; run the command again afterwards`;
/// }
/// ```
fn what_to_do_about_a_system_answer(program: &Path) -> String {
    return format!(
        "read the system's answer above: it names what refused, such as too many open files or an input/output error on the file system that holds `{}`, and freeing or repairing that is the way out; run the command again afterwards",
        program.display()
    );
}

/// What:
/// `pub(crate) fn the_exit_status_part() -> String` is the third part a start that did not happen prints:
/// the sentence that says what [`EXEC_FAILED_EXIT_CODE`] means.
/// Why:
/// Two states end a run with that status,
/// a start that was refused (built by `the_message` below) and the loop guard's cap (`shim.rs`),
/// and neither may print a number a person has to look up.
/// Both read the sentence from here,
/// so the words cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theExitStatusPart(): string {
///   return `pnpm-shadow: exit status: pnpm-shadow exits with ${EXEC_FAILED_EXIT_CODE}, the shell convention for a program that was found but could not be started; the command you ran therefore reports ${EXEC_FAILED_EXIT_CODE}, not an exit status of pnpm's own, and nothing of pnpm ran`;
/// }
/// ```
pub(crate) fn the_exit_status_part() -> String {
    return format!(
        "pnpm-shadow: exit status: pnpm-shadow exits with {EXEC_FAILED_EXIT_CODE}, the shell convention for a program that was found but could not be started; the command you ran therefore reports {EXEC_FAILED_EXIT_CODE}, not an exit status of pnpm's own, and nothing of pnpm ran"
    );
}

/// What:
/// `fn the_message(program: &Path, words: &CauseAndRemedy) -> String` builds the three parts a refused start prints:
/// what happened,
/// what to do next,
/// and what the exit status means.
/// Why:
/// This is the only text a person sees for a start that did not happen,
/// so it is built once and printed by every arm,
/// and every caller then returns `EXEC_FAILED_EXIT_CODE`,
/// which the third part explains.
/// That third part is `the_exit_status_part` above,
/// which the loop guard's cap prints too.
/// An arm that ends with another status needs a function of its own rather than this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theMessage(program: string, words: CauseAndRemedy): string {
///   return [
///     `pnpm-shadow: could not start ${program}: ${words.cause}`,
///     `pnpm-shadow: what to do: ${words.remedy}`,
///     theExitStatusPart(),
///   ].join('\n');
/// }
/// ```
fn the_message(
    program: &Path,
    words: &CauseAndRemedy,
) -> String {
    return format!(
        "pnpm-shadow: could not start {}: {}\npnpm-shadow: what to do: {}\n{}",
        program.display(),
        words.cause,
        words.remedy,
        the_exit_status_part()
    );
}

/// What:
/// `pub fn describe_refused_start(program: &Path, refusal: &VetRefusal) -> String` builds the three parts the shadow
/// prints for a program the start check refused.
/// Why:
/// The check refuses a program in two ways,
/// a file that is or leads to a shadow and a file the system would not open,
/// and each needs its own repair:
/// the kind of the open's own answer chooses the arm,
/// so nothing a refusal carries is dropped on the way here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function describeRefusedStart(program: string, refusal: VetRefusal): string {
///   const words = refusal.kind === 'leads-to-shadow'
///     ? { cause: refusal.sentence, remedy: `put the real \`pnpm\` before the shadows on PATH, or remove the program on PATH that is or leads to a shadow, then run the command again` }
///     : wordsForAnOpenFailure(program, refusal.error);
///   return theMessage(program, words);
/// }
/// ```
pub fn describe_refused_start(
    program: &Path,
    refusal: &VetRefusal,
) -> String {
    let words: CauseAndRemedy = match refusal {
        VetRefusal::LeadsToShadow {
            sentence,
        } => CauseAndRemedy {
            cause: sentence.clone(),
            remedy: format!(
                "put the real `{SHADOWED_NAME}` before the shadows on PATH, or remove the program on PATH that is or leads to a shadow, then run the command again"
            ),
        },
        VetRefusal::NotOpened {
            error,
        } => match error.kind() {
            ErrorKind::NotFound => the_words_of_a_program_that_is_gone(error),
            ErrorKind::PermissionDenied => CauseAndRemedy {
                cause: error.to_string(),
                remedy: format!(
                    "this account may not open the file, nor open it by path alone, so a folder on the way to it denies the search, or the file denies every read: let this account search every folder above it and read the file (`ls -ld` on each names the mode), then run the command again"
                ),
            },
            _ => the_words_of_a_fault_no_arm_names(program, error),
        },
    };
    return the_message(program, &words);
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
/// 560 and 600 bytes naming an interpreter nothing answers on,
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
/// `fn the_words_of_a_start_the_kernel_could_not_find(program: &Path, error: &Error) -> CauseAndRemedy` is the arm for
/// the kernel's `ENOENT`,
/// which names neither of the two files it can be about.
/// Why:
/// The file a person can see may be the one that is gone,
/// or it may be there with an interpreter or loader that is not,
/// and only its own bytes say which;
/// each of those states is repaired by a different command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWordsOfAStartTheKernelCouldNotFind(program: string, error: Error): CauseAndRemedy {
///   if (!theProgramIsThereAndExecutable(program)) return theWordsOfAProgramThatIsGone(error);
///   try {
///     const line = scriptInterpreterLine(program);
///     return line === undefined ? loaderWords() : interpreterWords(line);
///   } catch (read) {
///     return read.kind === 'not-found' ? theWordsOfAProgramThatIsGone(error) : unreadableWords(read);
///   }
/// }
/// ```
fn the_words_of_a_start_the_kernel_could_not_find(
    program: &Path,
    error: &Error,
) -> CauseAndRemedy {
    // What:     `the_program_is_there_and_executable(program)` asks the file system what stands at the path now; the
    //           `!` in front of it means this arm runs for a file that is gone or is not a program anybody could run.
    // Why:      That is the case the system's own sentence is true of, and it is the case a start must still report
    // as `No such file or directory` (issue 6753's second control).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!theProgramIsThereAndExecutable(program)) return theWordsOfAProgramThatIsGone(error);
    // ```
    if !the_program_is_there_and_executable(program) {
        return the_words_of_a_program_that_is_gone(error);
    }
    // What:     `let words: CauseAndRemedy = match script_interpreter_line(program) { ... }` takes that answer apart by
    //           its cases and binds the two sentences one of them answers; a match arm's value is an expression, so no
    //           arm needs a `return` of its own.
    // Why:      One sentence is chosen from four states, and the single `return` below builds the text once,
    // so the program is named in one format string and no arm can print a line without it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let words: CauseAndRemedy;
    // try { const line = scriptInterpreterLine(program); words = line === undefined ? loaderWords() : interpreterWords(line); }
    // catch (read) { words = read.kind === 'not-found' ? theWordsOfAProgramThatIsGone(error) : unreadableWords(read); }
    // ```
    let words: CauseAndRemedy = match script_interpreter_line(program) {
        // What:     A read failure of the kind `NotFound` means the file went between the probe above and this read,
        // so nothing is there to name and the arm answers the sentence about a program that is gone.
        // Why:      The system's own words are true of a file that is not there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // catch (read) { if (read.kind === 'not-found') words = theWordsOfAProgramThatIsGone(error); }
        // ```
        Err(read) if read.kind() == ErrorKind::NotFound => {
            the_words_of_a_program_that_is_gone(error)
        }
        // What:     Every other read failure is a file that is there and cannot be read, so the arm answers a sentence
        // about the read and about the two ways out.
        // Why:
        // The mode named first only lets the next line say which file is missing,
        // and the install named second is the repair of the start itself,
        // so a person is not sent to a mode that leaves the command failing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // catch (read) { words = {
        //   cause: `the file exists and is executable, but what it needs cannot be named: reading its first line answered ${read}`,
        //   remedy: `give the file a mode this account can read (\`chmod u+r\` on ${program}), then run the command again so that the line can name the interpreter or loader that is missing, or install the real \`pnpm\` again, which writes a whole new copy of the file and the files it names into place`,
        // }; }
        // ```
        Err(read) => the_words_of_a_first_line_that_cannot_be_read(program, &read),
        // What:     `Ok(Some(line))` is a script, and `line` is the text of its first line, which is what names the
        // interpreter nothing answers on; `{line:?}` writes that text the way a path is written beside it, escaped and
        // between quotes, so a line holding a control character stays one line.
        // Why:      The person repairs it by naming an interpreter that is there, or by replacing the file with a
        // program this machine can run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // words = {
        //   cause: `the file exists and is executable, but the interpreter its first line names is not there: its first line is ${JSON.stringify(line)}`,
        //   remedy: 'name an interpreter that is there on that line, or replace the file with a program this machine can run, then run the command again',
        // };
        // ```
        Ok(Some(line)) => CauseAndRemedy {
            cause: format!(
                "the file exists and is executable, but the interpreter its first line names is not there: its first line is {line:?}"
            ),
            remedy: String::from(
                "name an interpreter that is there on that line, or replace the file with a program this machine can run, then run the command again",
            ),
        },
        // What:     `Ok(None)` is an executable that is no script: a compiled program, which the kernel starts through
        // the loader written inside it.
        // Why:      A loader that is not there answers the same `ENOENT`, and the repair is a build for this machine
        // or the loader the program was built against.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // words = {
        //   cause: 'the file exists and is executable, but the loader it was built to need is not there, so the kernel would not start it',
        //   remedy: 'use a build of the program made for this machine, or install the loader it was built against, then run the command again',
        // };
        // ```
        Ok(None) => CauseAndRemedy {
            cause: String::from(
                "the file exists and is executable, but the loader it was built to need is not there, so the kernel would not start it",
            ),
            remedy: String::from(
                "use a build of the program made for this machine, or install the loader it was built against, then run the command again",
            ),
        },
    };
    // What:     `words` is this call's answer, which the caller prints with the program named once.
    // Why:      The two sentences are chosen here and printed there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return words;
    // ```
    return words;
}

/// What:
/// `fn the_words_of_a_first_line_that_cannot_be_read(program: &Path, read: &Error) -> CauseAndRemedy` is the arm for a
/// file that is there and executable and whose first line this shadow could not read,
/// chosen by the read's own kind.
/// Why:
/// A mode this account may not read is repaired by the mode,
/// while a read that failed for a reason of the system's own (a descriptor shortage,
/// an input/output error) is repaired by freeing or repairing that reason:
/// one sentence for both would send half the states to a `chmod` that changes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWordsOfAFirstLineThatCannotBeRead(program: string, read: Error): CauseAndRemedy {
///   const cause = `the file exists and is executable, but what it needs cannot be named: reading its first line answered ${read}`;
///   if (read.kind === 'permission-denied') return { cause, remedy: `give the file a mode this account can read (\`chmod u+r\` on ${program}), then run the command again so that the line can name the interpreter or loader that is missing, or install the real \`pnpm\` again, which writes a whole new copy of the program into place` };
///   return { cause, remedy: whatToDoAboutASystemAnswer(program) };
/// }
/// ```
fn the_words_of_a_first_line_that_cannot_be_read(
    program: &Path,
    read: &Error,
) -> CauseAndRemedy {
    // What:     The cause is the same for both kinds: the file is there, and this shadow could not read what it needs.
    // Why:      The system's own answer for the read is the evidence, whichever kind it is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cause = `the file exists and is executable, but what it needs cannot be named: reading its first line answered ${read}`;
    // ```
    let cause: String = format!(
        "the file exists and is executable, but what it needs cannot be named: reading its first line answered {read}"
    );
    // What:     `match read.kind()` chooses the repair: the mode for a denied read, and the system's own answer for
    //           every other reason.
    // Why:      A `chmod` repairs a mode and nothing else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const remedy = read.kind === 'permission-denied' ? chmodAdvice : whatToDoAboutASystemAnswer(program);
    // ```
    let remedy: String = match read.kind() {
        ErrorKind::PermissionDenied => format!(
            "give the file a mode this account can read (`chmod u+r` on {}), then run the command again so that the line can name the interpreter or loader that is missing, or install the real `{SHADOWED_NAME}` again, which writes a whole new copy of the program into place",
            program.display()
        ),
        _ => what_to_do_about_a_system_answer(program),
    };
    // What:     The two sentences as this arm's answer.
    // Why:      The caller prints them with the program named once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { cause, remedy };
    // ```
    return CauseAndRemedy {
        cause,
        remedy,
    };
}

/// What:
/// `pub fn describe_failed_start(program: &Path, error: &Error) -> String` is the three parts printed for a start the
/// system itself refused,
/// chosen by the error's kind and by what the program holds.
/// Why:
/// The kernel answers `ENOENT` both for a file that is not there and for a file whose interpreter or loader is not there,
/// so the sentence the system gives cannot be printed as it is:
/// the text has to say which of the two it found and what repairs it.
/// A start the check refused never reaches this function:
/// `StartRefusal` keeps the two shapes apart,
/// so the check's own refusal reaches `describe_refused_start`
/// and the sentences here are only for a system answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function describeFailedStart(program: string, error: Error): string {
///   let words: CauseAndRemedy;
///   switch (error.kind) {
///     case 'not-found': words = theWordsOfAStartTheKernelCouldNotFind(program, error); break;
///     case 'permission-denied': words = deniedWords(program, error); break;
///     case 'executable-file-busy': words = busyWords(program, error); break;
///     default: words = theWordsOfAFaultNoArmNames(program, error);
///   }
///   return theMessage(program, words);
/// }
/// ```
pub fn describe_failed_start(
    program: &Path,
    error: &Error,
) -> String {
    // What:     `let words: CauseAndRemedy = match error.kind() { ... }` chooses the arm by the system's own family
    //           of failure, and binds the two sentences that arm answers.
    // Why:      `Permission denied` is a mode, `Text file busy` is a write that ends, and `NotFound` is the answer
    // whose cause has to be worked out from the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let words: CauseAndRemedy;
    // switch (error.kind) { case 'not-found': ... case 'permission-denied': ... case 'executable-file-busy': ... default: ... }
    // ```
    let words: CauseAndRemedy = match error.kind() {
        // What:     `NotFound` is the answer whose cause the file's own bytes have to say.
        // Why:      It covers a program that is gone and a program whose interpreter or loader is not there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'not-found': words = theWordsOfAStartTheKernelCouldNotFind(program, error); break;
        // ```
        ErrorKind::NotFound => the_words_of_a_start_the_kernel_could_not_find(program, error),
        // What:     `PermissionDenied` is the system refusing this account the right to start the file.
        // Why:      A mode, a folder on the way, a script's interpreter and a `noexec` file system all answer it,
        // and the sentence names each of the four and its repair.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'permission-denied': words = {
        //   cause: `this account may not run the file, or may not run or enter something it needs (${error})`,
        //   remedy: `check what this account may run: the file's own mode (\`ls -l\` on ${program}), every folder on the way to it, and, when it is a script, the interpreter its first line names; give whichever denies this account a mode that allows it (\`chmod u+x\` on that file when it is yours), and check that the file system it sits on is not mounted \`noexec\`, which refuses every program on it; then run the command again`,
        // }; break;
        // ```
        ErrorKind::PermissionDenied => CauseAndRemedy {
            cause: format!(
                "this account may not run the file, or may not run or enter something it needs ({error})"
            ),
            remedy: format!(
                "check what this account may run: the file's own mode (`ls -l` on {}), every folder on the way to it, and, when it is a script, the interpreter its first line names; give whichever denies this account a mode that allows it (`chmod u+x` on that file when it is yours), and check that the file system it sits on is not mounted `noexec`, which refuses every program on it; then run the command again",
                program.display()
            ),
        },
        // What:     `ExecutableFileBusy` is a file another process holds open for writing.
        // Why:      That write ends, so the arm says to wait for it and names the tool that shows who holds it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'executable-file-busy': words = {
        //   cause: `the file is open for writing by another process, so the kernel would not start it (${error})`,
        //   remedy: `wait for the write that holds it open to finish, which is what an install or an upgrade writing that file does (\`lsof\` on ${program} names the process holding it open), then run the command again`,
        // }; break;
        // ```
        ErrorKind::ExecutableFileBusy => CauseAndRemedy {
            cause: format!(
                "the file is open for writing by another process, so the kernel would not start it ({error})"
            ),
            remedy: format!(
                "wait for the write that holds it open to finish, which is what an install or an upgrade writing that file does (`lsof` on {} names the process holding it open), then run the command again",
                program.display()
            ),
        },
        // What:     Every other kind is a fault this crate has no sentence of its own for, so the system's own words
        // stand and the repair names what they say.
        // Why:      A made-up cause would be a guess.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // default: words = theWordsOfAFaultNoArmNames(program, error);
        // ```
        _ => the_words_of_a_fault_no_arm_names(program, error),
    };
    return the_message(program, &words);
}

/// What:
/// `enum StartRefusal` is one start that did not happen,
/// in the two shapes a start can fail in:
/// the check refused the program,
/// or the system refused the start.
/// Why:
/// The two need different sentences,
/// and a caller that printed one through the other's arm would offer a repair the state does not have:
/// a shadow's refusal needs a `PATH` change,
/// and a program fault needs the system's own answer read.
/// The shape is a value here,
/// so no caller reads a text back to guess where it came from,
/// and a check refusal never becomes an `std::io::Error` that claims to be a system answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StartRefusal = { kind: 'the check refused'; refusal: VetRefusal } | { kind: 'the system refused'; error: Error };
/// ```
#[derive(Debug)]
pub enum StartRefusal {
    /// What:
    /// `RefusedByTheCheck { refusal }` is the shape of a start the check refused.
    /// Why:
    /// The sentences for that state are the check's own,
    /// and only the refusal says which of its two shapes it found.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'the check refused'; refusal: VetRefusal }
    /// ```
    RefusedByTheCheck {
        /// The check's refusal whole:
        /// the system's error for a program it could not open,
        /// or the sentence naming the shadow the file is or leads to.
        refusal: VetRefusal,
    },
    /// What:
    /// `RefusedByTheSystem { error }` is the shape of a start the kernel refused.
    /// Why:
    /// The kind of that error is what chooses the sentence here,
    /// and a system answer is no refusal of this shadow's check.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'the system refused'; error: Error }
    /// ```
    RefusedByTheSystem {
        /// The system's own error,
        /// kind and text together.
        error: Error,
    },
}

/// What:
/// `pub fn describe_start_refusal(program: &Path, refusal: &StartRefusal) -> String` builds the three parts a person
/// reads for a start that did not happen,
/// from whichever shape the start answered with.
/// Why:
/// The two start sites print one text each,
/// and the shape decides which sentences are true of the state:
/// the check's refusal is read by `describe_refused_start` and the system's answer by `describe_failed_start`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function describeStartRefusal(program: string, refusal: StartRefusal): string {
///   return refusal.kind === 'the check refused'
///     ? describeRefusedStart(program, refusal.refusal)
///     : describeFailedStart(program, refusal.error);
/// }
/// ```
pub fn describe_start_refusal(
    program: &Path,
    refusal: &StartRefusal,
) -> String {
    // What:     `match refusal` takes the value apart by the shape it carries; `return` inside an arm hands the built
    //           text back, so no arm falls through to another.
    // Why:      A refusal that reached the other shape's sentences would name a repair its state does not have.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (refusal.kind) { case 'the check refused': return describeRefusedStart(...); case 'the system refused': return describeFailedStart(...); }
    // ```
    return match refusal {
        StartRefusal::RefusedByTheCheck {
            refusal: checked,
        } => describe_refused_start(program, checked),
        StartRefusal::RefusedByTheSystem {
            error,
        } => describe_failed_start(program, error),
    };
}
