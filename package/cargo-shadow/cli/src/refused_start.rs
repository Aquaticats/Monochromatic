//! What:
//! What a start this crate could not make prints,
//! built in one place:
//! the cause the start found,
//! the line that says what to do about it,
//! and the line that says what the exit status means.
//! Why:
//! Four places of the shadow mode report a start that did not happen,
//! and every one of them ends with `EXEC_FAILED_EXIT_CODE`.
//! Each printed the cause alone,
//! so a person who met `126` took it for an exit status of the cargo command's own,
//! and a script that keys on a status decided on a run that never happened.
//! Then the cause alone also left a person with nothing to do about it:
//! for a script whose interpreter is gone and a program whose loader is gone,
//! the kernel answers the same `No such file or directory`,
//! and the cause names the program file,
//! which exists in both.
//! The words live here,
//! once,
//! so no site can print a part the others do not,
//! and a unit test can read them for both shapes a refusal comes in:
//! the sentence the start's check answers,
//! which no fixture reaches because the `PATH` lookup passes such a candidate over,
//! and the system's own answer,
//! which the kernel gives for a program it will not start.
//! A person meets the same three parts whichever shadow of this repository refuses
//! (`package/pnpm-shadow/cli/README.md`,
//! section "The three parts of a refused start").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // refused-start.ts
//! type RefusedStart =
//!   | { kind: 'the check refused'; refusal: CheckRefusal }
//!   | { kind: 'the system refused'; program: string; error: Error };
//! export function printed(refused: RefusedStart): string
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
/// The shape of a start the system refused carries exactly that answer,
/// and its text is the part of the print the system wrote;
/// the family of failure chooses the sentence about what to do,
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
/// The system's answer names no program of its own,
/// so the print names the one the lookup chose,
/// lent by the caller for the moment the text is built.
/// (`PathBuf` and `std::ffi::OsStr` are the siblings:
/// the first owns a path this module only reads,
/// the second holds the path's own bytes and cannot print itself as a path.)
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A path is a string: no import.
/// ```
use std::path::Path;

/// Imports the exit code every refused start ends with,
/// and the name of the tool this program stands in for.
/// Why:
/// The last part of the print says what that number means,
/// and it names the tool whose exit status the command's own status is not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EXEC_FAILED_EXIT_CODE, SHADOWED_NAME } from './constants';
/// ```
use crate::constants::{
    EXEC_FAILED_EXIT_CODE,
    SHADOWED_NAME,
};

/// Imports what the start's check found,
/// as the value the check hands a caller.
/// Why:
/// The sentence about what to do in the check's state is chosen by what the check found,
/// and a bare sentence cannot tell a file that went from a file that is a shadow:
/// reading the text back to guess would be a second rule that can disagree with the check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CheckRefusal } from './real_binary';
/// ```
use crate::real_binary::CheckRefusal;

/// What:
/// `pub enum RefusedStart<'a>` is one start that did not happen,
/// in the two shapes a start fails in:
/// the check refused the program it was given,
/// or the system refused to start it.
/// Why:
/// The two shapes do not carry the same evidence:
/// the check answers what it found,
/// while the system answers an error that names no program at all.
/// Keeping the shape a value rather than a text means no site can print one shape's words for the other,
/// and the parts about what to do and about the exit status are each built for both,
/// because both callers return that same status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RefusedStart =
///   | { kind: 'the check refused'; refusal: CheckRefusal }
///   | { kind: 'the system refused'; program: string; error: Error };
/// ```
#[derive(Debug)]
pub enum RefusedStart<'a> {
    /// What:
    /// `RefusedByTheCheck { refusal }` is the shape of a start the check refused,
    /// and `refusal` is what the check found:
    /// a file it could not open,
    /// a file that names this program itself,
    /// or a file that is,
    /// or leads to,
    /// a shadow.
    /// Why:
    /// The check's answer already names the program and says what it found there,
    /// so this shape carries no path of its own and its print adds none;
    /// what the check found is what chooses the sentence about what to do.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'the check refused'; refusal: CheckRefusal }
    /// ```
    RefusedByTheCheck {
        /// What the check found,
        /// lent for the moment the print is built.
        refusal: &'a CheckRefusal,
    },
    /// What:
    /// `RefusedByTheSystem { program, error }` is the shape of a start the kernel refused,
    /// with the program the lookup chose and the system's own answer.
    /// Why:
    /// The system's answer names no program,
    /// so the print has to name the one a person's `PATH` led to,
    /// or the reader cannot tell which file refused.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'the system refused'; program: string; error: Error }
    /// ```
    RefusedByTheSystem {
        /// The path the lookup chose,
        /// lent for the moment the print is built.
        program: &'a Path,
        /// The system's own answer,
        /// with its kind and its text together.
        error: &'a Error,
    },
}

/// What:
/// `impl RefusedStart` holds the one place the text of a refused start is built.
/// Why:
/// The four sites and the unit tests all read the same words from here,
/// so a part added for one shape cannot go missing from another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on the RefusedStart type.
/// ```
impl RefusedStart<'_> {
    /// What:
    /// `pub fn printed(&self) -> String` is the whole text the shadow prints for this start:
    /// the cause on one line,
    /// what to do about it on the next,
    /// and what the exit status means on the last.
    /// Why:
    /// This is the only text a person sees for a start that did not happen,
    /// so it is built once and printed by every site,
    /// and every site then returns `EXEC_FAILED_EXIT_CODE`,
    /// which the last line explains.
    /// An arm that ends with another status keeps its own words and does not come through here:
    /// the install step's message ends `1`,
    /// so it is no refused start and is printed where it is built (`src/cargo_run.rs`).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function printed(refused: RefusedStart): string {
    ///   return [theCause(refused), theWhatToDo(refused), theStatusPart()].join('\n');
    /// }
    /// ```
    pub fn printed(&self) -> String {
        // What:     `self.the_start().the_two_parts()` answers the cause and the repair after the shape is resolved, and
        //           `the_status_part()` answers the line that never differs; `format!` puts the three on their own lines.
        // Why:      The cause and the repair differ by shape and the status part never does, so each is built by the call
        //           that owns its words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [cause, whatToDo] = theTwoParts(theStart(self));
        // return [cause, whatToDo, theStatusPart()].join('\n');
        // ```
        let (cause, what_to_do): (String, String) = self.the_start().the_two_parts();
        return format!("{cause}\n{what_to_do}\n{}", the_status_part());
    }

    /// What:
    /// `fn the_start(&self) -> RefusedStart<'_>` is this start with the check's refusal resolved out of the error a
    /// start handed back.
    /// Why:
    /// The spawn path hands its failure back as one `std::io::Error`,
    /// and that error carries either the kernel's own answer or the check's refusal as its own value
    /// (`crate::real_binary::CheckRefusal`).
    /// Resolving it once means each sentence is chosen by the state that is really there,
    /// and the check's refusal never prints as the kernel's,
    /// which named the path twice and offered a repair the state does not have
    /// (`package/cargo-shadow/cli/doc/second-pass-read-of-0.1.5-alpha.37-and-alpha.38-of-2026-12-07.md`,
    /// L-1).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function theStart(refused: RefusedStart): RefusedStart {
    ///   if (refused.kind === 'the system refused') { const refusal = theChecksRefusalInside(refused.error); if (refusal) return { kind: 'the check refused', refusal }; }
    ///   return refused;
    /// }
    /// ```
    fn the_start(&self) -> RefusedStart<'_> {
        // What:     `match self` keeps the check's shape as it is and hands the system's to the function that looks
        //           inside its error.
        // Why:      A check's refusal carries no error to look inside, and a kernel answer carries no refusal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return refused.kind === 'the check refused' ? refused : theStartASystemErrorCarries(refused.program, refused.error);
        // ```
        return match self {
            RefusedStart::RefusedByTheCheck {
                refusal,
            } => RefusedStart::RefusedByTheCheck {
                refusal,
            },
            RefusedStart::RefusedByTheSystem {
                program,
                error,
            } => the_start_a_system_error_carries(program, error),
        };
    }

    /// What:
    /// `fn the_two_parts(&self) -> (String, String)` is the cause and the repair of one resolved shape,
    /// which every printed part is built from.
    /// Why:
    /// The second part is a prefix and a sentence that differ by shape,
    /// and building them together keeps the prefix from going missing on one arm.
    /// The pair is a tuple of owned text
    /// (the siblings a reader might expect are a small struct and two calls at each site;
    /// a tuple is what two values of one answer are in this language,
    /// and two calls would choose the shape twice).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function theTwoParts(refused: RefusedStart): [string, string] {
    ///   return [theCause(refused), theWhatToDo(refused)];
    /// }
    /// ```
    fn the_two_parts(&self) -> (String, String) {
        // What:     The two sentences the shape's own arms build, as one answer.
        // Why:      `printed` puts them on their own lines, and each is chosen by the state this value names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [theCause(self), theWhatToDo(self)];
        // ```
        return (self.the_cause(), self.the_what_to_do());
    }

    /// What:
    /// `fn the_cause(&self) -> String` is the first line of the print:
    /// the check's own answer,
    /// or the sentence `cargo-shadow` writes around the system's answer.
    /// Why:
    /// A person reading the line has to know which file was chosen and what refused it,
    /// and only the check's answer can say what the check found,
    /// while only this program can name the program the system refused.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function theCause(refused: RefusedStart): string {
    ///   return refused.kind === 'the check refused'
    ///     ? `cargo-shadow: ${refused.refusal}`
    ///     : `cargo-shadow: could not start ${refused.program}: ${refused.error}`;
    /// }
    /// ```
    fn the_cause(&self) -> String {
        // What:     `match self` reads the shape this start carries; each arm answers the line for that shape, so no
        //           arm falls through to another.
        // Why:      The check's answer is already a whole sentence about the program, and the system's answer is not.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (refused.kind) { case 'the check refused': ...; case 'the system refused': ... }
        // ```
        return match self {
            // What:     `RefusedByTheCheck { refusal }` is the check's answer, printed behind this program's name.
            // Why:      The answer names the program itself, so printing the path again would say it twice.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return `cargo-shadow: ${refusal}`;
            // ```
            RefusedStart::RefusedByTheCheck {
                refusal,
            } => format!("cargo-shadow: {refusal}"),
            // What:     `RefusedByTheSystem { program, error }` prints the program's path and the system's own words
            //           after the words that say no start happened.
            // Why:      The system names no program, and a reader needs the path to look at it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return `cargo-shadow: could not start ${program}: ${error}`;
            // ```
            RefusedStart::RefusedByTheSystem {
                program,
                error,
            } => format!(
                "cargo-shadow: could not start {}: {error}",
                program.display()
            ),
        };
    }

    /// What:
    /// `fn the_what_to_do(&self) -> String` is the second line of the print:
    /// the sentence that names the way out of the state the first line describes.
    /// Why:
    /// `AGENTS.md` rule `DGT` asks a diagnostic to explain every valid remediation path,
    /// and the state is what decides which paths exist:
    /// a shadow on `PATH` is repaired by a different command than a missing loader.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function theWhatToDo(refused: RefusedStart): string {
    ///   const remedy = refused.kind === 'the check refused'
    ///     ? theWhatToDoAfterTheCheckRefused(refused.refusal)
    ///     : theWhatToDoAfterTheSystemRefused(refused.program, refused.error);
    ///   return `cargo-shadow: what to do: ${remedy}`;
    /// }
    /// ```
    fn the_what_to_do(&self) -> String {
        // What:     `match self` hands each shape to the function that owns its sentences, and `what_to_do` is the
        //           prefix both of them are printed behind.
        // Why:      The prefix stands once, so no arm can print a repair without the words that mark it as one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const remedy = ...; return `cargo-shadow: what to do: ${remedy}`;
        // ```
        let what_to_do: String = match self {
            RefusedStart::RefusedByTheCheck {
                refusal,
            } => the_what_to_do_after_the_check_refused(refusal),
            RefusedStart::RefusedByTheSystem {
                program,
                error,
            } => the_what_to_do_after_the_system_refused(program, error),
        };
        return format!("cargo-shadow: what to do: {what_to_do}");
    }
}

/// What:
/// `fn the_what_to_do_after_the_check_refused(refusal: &CheckRefusal) -> String` is the repair for a start this
/// program's own check refused.
/// Why:
/// The check answers four states,
/// and each has its own way out:
/// a shadow on `PATH` is removed or passed over,
/// while a file this account may not open is a mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWhatToDoAfterTheCheckRefused(refusal: CheckRefusal): string {
///   switch (refusal.kind) {
///     case 'not-opened': return refusal.error.kind === 'not-found' ? gone() : refusal.error.kind === 'permission-denied' ? mode() : systemAnswer(refusal.error);
///     default: return `put the real \`cargo\` before the shadows on PATH, ...`;
///   }
/// }
/// ```
fn the_what_to_do_after_the_check_refused(refusal: &CheckRefusal) -> String {
    // What:     `match refusal` takes what the check found apart by its shape, and the `NotOpened` arm asks the open's
    //           own family of failure for the rest.
    // Why:      A file the check could not open and a file that is a shadow are repaired by different commands, and only
    //           the shape says which state this is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (refusal.kind) { case 'not-opened': ...; case 'this-program-itself': ...; case 'leads-to-shadow': ...; }
    // ```
    return match refusal {
        // What:     `CheckRefusal::NotOpened { error }` is the file the check could not open, and its family decides
        //           whether the file has gone, is denied to this account, or answered something else.
        // Why:      The three are repaired differently: a run again, a mode, or the fault the system named.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'not-opened': return error.kind === 'not-found' ? goneByTheCheck() : error.kind === 'permission-denied' ? notOpened() : systemAnswer(error);
        // ```
        CheckRefusal::NotOpened {
            error,
        } => match error.kind() {
            // What:     `ErrorKind::NotFound` is a path nothing stands at any more: the lookup found it a moment ago.
            // Why:      A file that went is put back or waited for, and the command runs again.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'not-found': return 'the check found this path a moment ago, ...';
            // ```
            ErrorKind::NotFound => format!(
                "the check found this path a moment ago, so the file, or a folder on the way to it, is not there any more: run the command again, and if this line comes back, install the real `{SHADOWED_NAME}` again or put the folder that holds it before this one on PATH"
            ),
            // What:     `ErrorKind::PermissionDenied` is a file this account may neither read nor open by path alone.
            // Why:      Only the modes of the folders above it and of the file itself can deny both, and each is named.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'permission-denied': return 'this account may not open the file, nor open it by path alone, ...';
            // ```
            ErrorKind::PermissionDenied => String::from(
                "this account may not open the file, nor open it by path alone, so a folder on the way to it denies the search, or the file denies every read: let this account search every folder above it and read the file (`ls -ld` on each names the mode), then run the command again",
            ),
            // What:     Every other answer is a fault the check's own words name, such as too many open files.
            // Why:      A made-up cause would be a guess, and the remedy is to repair what the answer names.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // default: return `read the system's answer in the line above: ...`;
            // ```
            _ => String::from(
                "read the system's answer in the line above: it names what refused, such as too many open files or an input/output error on the file system, and freeing or repairing that is the way out; run the command again afterwards",
            ),
        },
        // What:     `CheckRefusal::ThisProgramItself { .. }` is a path a swap made name this very program, which is a
        //           shadow of the tool a person meant to run.
        // Why:      The way out of every shadow on PATH is the same one, and the answer needs no words of its own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'this-program-itself': return shadowsOnPath();
        // ```
        CheckRefusal::ThisProgramItself {
            ..
        } => the_way_out_of_a_shadow_on_path(),
        // What:     `CheckRefusal::LeadsToShadow { .. }` is a launcher whose record leads to a shadow of the tool.
        // Why:      It is the same state as the arm above, so it prints the same way out.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'leads-to-shadow': return shadowsOnPath();
        // ```
        CheckRefusal::LeadsToShadow {
            ..
        } => the_way_out_of_a_shadow_on_path(),
    };
}

/// What:
/// `fn the_way_out_of_a_shadow_on_path() -> String` is the repair for a program on `PATH` that is,
/// or leads to,
/// a shadow of the tool.
/// Why:
/// Three states print it (the check found this program itself, or another shadow, and a start that names one),
/// so the words stand once and no arm can offer a different repair for the same state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWayOutOfAShadowOnPath(): string {
///   return `put the real \`cargo\` before the shadows on PATH, or remove the program on PATH that is or leads to a shadow, then run the command again`;
/// }
/// ```
fn the_way_out_of_a_shadow_on_path() -> String {
    // What:     The two commands a person has are reordering the list and removing the shadow, and the sentence names
    //           both before it says to run the command again.
    // Why:      Either one repairs the state, and `DGT` asks for every valid path to be named.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `put the real \`cargo\` before the shadows on PATH, ...`;
    // ```
    return format!(
        "put the real `{SHADOWED_NAME}` before the shadows on PATH, or remove the program on PATH that is or leads to a shadow, then run the command again"
    );
}

/// What:
/// `fn the_what_to_do_after_the_system_refused(program: &Path, error: &Error) -> String` is the repair for a start the
/// kernel refused.
/// Why:
/// The kernel's answer chooses the state,
/// and one of its families carries two states:
/// `No such file or directory` is a file that went and a file whose interpreter or loader is not there,
/// and only the program's own bytes tell them apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWhatToDoAfterTheSystemRefused(program: string, error: Error): string {
///   switch (error.kind) {
///     case 'not-found': return theWordsOfAStartTheKernelCouldNotFind(program, error);
///     case 'permission-denied': return mode();
///     case 'executable-file-busy': return busy();
///     default: return systemAnswer();
///   }
/// }
/// ```
fn the_what_to_do_after_the_system_refused(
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
        // case 'not-found': return theWordsOfAStartTheKernelCouldNotFind(program, error);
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
        // default: return theWordsOfAFaultNoArmNames(program);
        // ```
        _ => the_what_to_do_about_a_system_answer(),
    };
}

/// What:
/// `fn the_what_to_do_when_the_kernel_found_nothing(program: &Path) -> String` is the repair for the kernel's `ENOENT`,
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
///   const first = readFirstLine(program);
///   if (first instanceof Error) return first.kind === 'not-found' ? gone() : unreadable(first);
///   const line = asText(first);
///   return line.startsWith('#!') ? interpreter(theInterpreterTheLineNames(line)) : loader();
/// }
/// ```
fn the_what_to_do_when_the_kernel_found_nothing(program: &Path) -> String {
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
    // const read = firstLineOf(program);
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
/// `fn the_what_to_do_when_the_program_is_gone() -> String` is the repair for a chosen path nothing stands
/// at any more:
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
fn the_what_to_do_when_the_program_is_gone() -> String {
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
/// `fn the_what_to_do_when_the_first_line_cannot_be_read(program: &Path, read: &Error) -> String` is the repair for a
/// file that is there and executable and whose first line this program may not read.
/// Why:
/// The line that names the interpreter or the loader cannot be read,
/// so the first repair is the mode that lets the next diagnosis name it,
/// and the second is the install that writes a whole new copy of the program into place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWhatToDoWhenTheFirstLineCannotBeRead(program: string, read: Error): string {
///   if (read.kind === 'permission-denied') return `give the file a mode this account can read (\`chmod u+r\` on ${program}), ...`;
///   return theWordsOfAFaultNoArmNames();
/// }
/// ```
fn the_what_to_do_when_the_first_line_cannot_be_read(
    program: &Path,
    read: &Error,
) -> String {
    // What:     `match read.kind()` chooses the repair: the mode for a denied read, and the system's own answer for
    //           every other reason.
    // Why:      A `chmod` repairs a mode and nothing else, so a read that failed for another reason is sent elsewhere.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return read.kind === 'permission-denied' ? chmodAdvice : systemAnswer();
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
        // default: return systemAnswer();
        // ```
        _ => the_what_to_do_about_a_system_answer(),
    };
}

/// What:
/// `fn the_what_to_do_about_a_system_answer() -> String` is the repair for an answer this crate has no sentence of its
/// own for,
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
fn the_what_to_do_about_a_system_answer() -> String {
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
/// `fn the_first_line_of(program: &Path) -> std::io::Result<Vec<u8>>` reads the start of a file and answers the bytes
/// its first line is made of.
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
fn the_first_line_of(program: &Path) -> std::io::Result<Vec<u8>> {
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
/// `fn the_interpreter_the_line_names(first_line: &str) -> String` is the path a script's first line names as its
/// interpreter.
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
fn the_interpreter_the_line_names(first_line: &str) -> String {
    // What:     `first_line.trim_start_matches("#!")` drops the two characters a script's first line begins with, which
    //           the caller has already read; `.trim_start()` drops the spaces and tabs the kernel skips after them.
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

/// What:
/// `fn the_status_part() -> String` is the line that says what the exit status of a refused start means.
/// Why:
/// `126` is the shell's convention for a program that was found and could not be started,
/// which says nothing about the cargo command a person typed:
/// a script that read the number as cargo's own decided on a run that never happened.
/// The words are `pnpm-shadow`'s for the same event
/// (`package/pnpm-shadow/cli/src/refused_start.rs`,
/// the format string of `the_message`),
/// so a person meets the same sentence whichever shadow refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theStatusPart(): string {
///   return `cargo-shadow: exit status: cargo-shadow exits with ${EXEC_FAILED_EXIT_CODE}, the shell convention for a program that was found but could not be started; the command you ran therefore reports ${EXEC_FAILED_EXIT_CODE}, not an exit status of ${SHADOWED_NAME}'s own, and nothing of ${SHADOWED_NAME} ran`;
/// }
/// ```
fn the_status_part() -> String {
    // What:     `EXEC_FAILED_EXIT_CODE` is read twice and `SHADOWED_NAME` twice: once for the number this program's
    //           status is, once for the number the command reports, once for whose status it is not, and once for whose
    //           work did not happen.
    // Why:      A reader who is told one number twice can see the two are the same, and the tool's own name is what
    //           keeps this sentence true of `cargo` and not of this program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cargo-shadow: exit status: cargo-shadow exits with ${EXEC_FAILED_EXIT_CODE}, ...`;
    // ```
    return format!(
        "cargo-shadow: exit status: cargo-shadow exits with {EXEC_FAILED_EXIT_CODE}, the shell convention for a program that was found but could not be started; the command you ran therefore reports {EXEC_FAILED_EXIT_CODE}, not an exit status of {SHADOWED_NAME}'s own, and nothing of {SHADOWED_NAME} ran"
    );
}

/// What:
/// `pub fn the_start_a_system_error_carries<'a>(program: &'a Path, error: &'a Error) -> RefusedStart<'a>` is the shape a
/// start's failure is printed as:
/// the check's refusal when the error carries one,
/// and the kernel's own answer otherwise.
/// Why:
/// A start hands one `std::io::Error` back,
/// and the two states it can carry need two different first lines and two different repairs;
/// this is the one place the value behind that error is read,
/// so a site and a control both print the state that is really there
/// (`package/cargo-shadow/cli/doc/second-pass-read-of-0.1.5-alpha.37-and-alpha.38-of-2026-12-07.md`,
/// L-1).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theStartASystemErrorCarries(program: string, error: Error): RefusedStart {
///   const refusal = theChecksRefusalInside(error);
///   return refusal ? { kind: 'the check refused', refusal } : { kind: 'the system refused', program, error };
/// }
/// ```
pub fn the_start_a_system_error_carries<'a>(
    program: &'a Path,
    error: &'a Error,
) -> RefusedStart<'a> {
    // What:     `the_checks_refusal_inside(error)` asks whether this error carries the check's refusal; `Some` is that
    //           refusal and `if let` runs the arm only then.
    // Why:      The check's refusal names the program itself, so printing it through the system's shape would name the
    //           path twice and offer the wrong repair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (refusal) return { kind: 'the check refused', refusal };
    // ```
    if let Some(refusal) = the_checks_refusal_inside(error) {
        // What:     That refusal in the shape that prints the check's words, which is this call's answer.
        // Why:      One builder for those words, whichever site reached them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'the check refused', refusal };
        // ```
        return RefusedStart::RefusedByTheCheck {
            refusal,
        };
    }
    // What:     The kernel's own answer in the shape that names the program the lookup chose.
    // Why:      The system names no program, so the print adds the one a person's `PATH` led to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'the system refused', program, error };
    // ```
    return RefusedStart::RefusedByTheSystem {
        program,
        error,
    };
}

/// What:
/// `fn the_checks_refusal_inside(error: &Error) -> Option<&CheckRefusal>` answers the check's refusal an error carries,
/// or nothing when the error is the kernel's own answer.
/// Why:
/// A start hands its failure back as one `std::io::Error`,
/// and the two shapes it can carry have to be told apart by the value behind the error rather than by its text:
/// the check's refusal already names the program,
/// so printing it through the kernel's shape would name the path twice
/// (`package/cargo-shadow/cli/doc/second-pass-read-of-0.1.5-alpha.37-and-alpha.38-of-2026-12-07.md`,
/// L-1).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theChecksRefusalInside(error: Error): CheckRefusal | undefined {
///   const carried = error.cause;
///   return carried instanceof CheckRefusal ? carried : undefined;
/// }
/// ```
fn the_checks_refusal_inside(error: &Error) -> Option<&CheckRefusal> {
    // What:     `error.get_ref()` answers the value the error was built around, or `None` for an error built from an
    //           operating-system number; `if let` binds it and the `let` below states its type.
    // Why:      The kernel's own answers carry a number and no value, and those are the other shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const carried = error.cause;
    // ```
    if let Some(carried) = error.get_ref() {
        // What:     The annotation names `dyn std::error::Error`, the trait object a failed value is printed through,
        //           and drops the `Send` and `Sync` promises, because `downcast_ref` is asked of that trait object.
        // Why:      The type behind the trait object is what tells the two shapes apart.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const value: Error = carried;
        // ```
        let value: &(dyn std::error::Error + 'static) = carried;
        // What:     `value.downcast_ref::<CheckRefusal>()` asks whether the value behind the trait object is the check's
        //           refusal, and answers a loan to it in the present case.
        // Why:      Nothing is read back out of a text to guess where it came from.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return value instanceof CheckRefusal ? value : undefined;
        // ```
        return value.downcast_ref::<CheckRefusal>();
    }
    // What:     `None` is this call's answer for an error with no value behind it, which is the kernel's own.
    // Why:      That is the other shape, and its words are chosen from its family.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
/// `pub fn refused_by_the_check(refusal: &CheckRefusal) -> i32` prints the whole text for a start the check refused and
/// answers the status that text explains.
/// Why:
/// The print and the status are one decision:
/// a site that printed this text and ended with another number would make the last line false,
/// and a site that returned this number without the text would leave a person reading `126` with no explanation.
/// Both live here,
/// so the six lines a site needs are one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusedByTheCheck(refusal: CheckRefusal): number { console.error(printed({ kind: 'the check refused', refusal })); return EXEC_FAILED_EXIT_CODE; }
/// ```
pub fn refused_by_the_check(refusal: &CheckRefusal) -> i32 {
    // What:     `eprintln!` writes the whole text and its newline to standard error, and `RefusedStart::RefusedByTheCheck`
    //           is the shape that carries what the check found.
    // Why:      Cargo's standard output has already gone out, or never will, and the line about a start that did not
    //           happen belongs beside the command's own diagnostics.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.error(printed({ kind: 'the check refused', refusal }));
    // ```
    eprintln!(
        "{}",
        RefusedStart::RefusedByTheCheck {
            refusal,
        }
        .printed()
    );
    // What:     `EXEC_FAILED_EXIT_CODE` is the status the last printed line explains.
    // Why:      The caller returns it, so the number a script reads and the sentence a person reads cannot disagree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return EXEC_FAILED_EXIT_CODE;
    // ```
    return EXEC_FAILED_EXIT_CODE;
}

/// What:
/// `pub fn refused_by_the_system(program: &Path, error: &Error) -> i32` prints the whole text for a start that did not
/// happen and answers the status that text explains,
/// from the error a start handed back.
/// Why:
/// A start hands back one error,
/// and it carries one of two shapes:
/// the kernel's own answer,
/// or the check's refusal inside it as its own type
/// (`CheckRefusal`),
/// which a shell that prints the check's words as the kernel's would name the program twice
/// (`package/cargo-shadow/cli/src/shim.rs`,
/// the spawn path's `run_program`).
/// Both are starts that did not happen,
/// so both print the three parts,
/// and the shape the error carries is what chooses the words:
/// `RefusedStart::printed` resolves it, so this site names no shape at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusedByTheSystem(program: string, error: Error): number {
///   const refusal = error.cause instanceof CheckRefusal ? error.cause : undefined;
///   if (refusal) return refusedByTheCheck(refusal);
///   console.error(printed({ kind: 'the system refused', program, error }));
///   return EXEC_FAILED_EXIT_CODE;
/// }
/// ```
pub fn refused_by_the_system(
    program: &Path,
    error: &Error,
) -> i32 {
    // What:     `eprintln!` writes the whole text, and `RefusedStart::RefusedByTheSystem` is the shape that carries the
    //           path the lookup chose and the system's own answer,
    //           which may hold the check's refusal as its own value.
    // Why:      The system names no program, so this is the only place the path is added to its words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.error(printed({ kind: 'the system refused', program, error }));
    // ```
    eprintln!(
        "{}",
        RefusedStart::RefusedByTheSystem {
            program,
            error,
        }
        .printed()
    );
    // What:     `EXEC_FAILED_EXIT_CODE` is the status the last printed line explains.
    // Why:      Both start sites of the system's refusal return it, and the print says what it means once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return EXEC_FAILED_EXIT_CODE;
    // ```
    return EXEC_FAILED_EXIT_CODE;
}

/// What:
/// `#[cfg(test)] mod refused_start_tests;` declares the tests in `src/refused_start_tests.rs`;
/// the attribute compiles it only for test builds (a TS test file that production code never imports).
/// Why:
/// Its header says:
/// "The unit tests of the print of a refused start,"
/// so the words of that print are pinned where a change shows up as a red test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // refused_start_tests.test.ts, run by the test runner only
/// ```
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "refused_start_tests.rs"]
mod refused_start_tests;
