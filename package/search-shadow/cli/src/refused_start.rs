//! What:
//! What a start this crate could not make gives its caller:
//! the parts a person reads,
//! each on a line of its own:
//! the tool the person typed,
//! the program the lookup chose,
//! the system's own answer,
//! what to check,
//! and what the exit status means.
//! Why:
//! A person who typed `rg needle` and got nothing back reads only these parts,
//! so they have to say which `rg` was tried,
//! which of the faults this crate can tell apart happened,
//! what to do about that one,
//! and that the status `126` is the shell's convention for a program that was found and not started,
//! rather than a status of the tool's own.
//! The words about a shadow stay apart from the words about a program,
//! because a shadow is not a fault of the file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type StartFault = { kind: 'system'; error: Error } | { kind: 'shadow'; sentence: string };
//! type RefusedStart = { tool: string; program: string; fault: StartFault };
//! export function parts(refused: RefusedStart): string[]
//! export function exitStatusPart(tool: string): string
//! ```

/// What:
/// `use std::io::Error;` imports the error a refused start carries,
/// and `ErrorKind` imports its named kinds,
/// which the words are chosen by.
/// Why:
/// The kernel's answer is the only thing that says what went wrong,
/// and its kind and its number are how this module tells one cause from another.
use std::io::{
    Error,
    ErrorKind,
};

/// What:
/// `use std::fs;` imports the file-system module,
/// whose `metadata` is the `stat` the line about a missing file is chosen by.
/// Why:
/// The system's answer for a start cannot say whether the program itself is gone,
/// and a `stat` of its path at that moment can.
use std::fs;

/// What:
/// `use std::path::PathBuf;` imports the owned path type.
/// Why:
/// The program the lookup chose is kept as an owned path,
/// because the line is printed after the lookup's own values are gone.
use std::path::PathBuf;

/// What:
/// `use crate::constants::EXEC_FAILED_EXIT_CODE;` imports the status every refused start ends with.
/// Why:
/// The last part of a refused start says what that number means,
/// and a number typed here could drift from the one the callers return.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EXEC_FAILED_EXIT_CODE } from './constants';
/// ```
use crate::constants::EXEC_FAILED_EXIT_CODE;

/// What:
/// `use crate::named_interpreter::{MissingInterpreter, first_bytes, missing_interpreter};` imports the reader that
/// says which interpreter a program names and that is not there,
/// the reader of its first bytes,
/// and their answers.
/// Why:
/// `execve` answers one error for "the program is gone" and "the interpreter it names is gone",
/// and only the program's own bytes say which of the two happened.
use crate::named_interpreter::{
    MissingInterpreter,
    first_bytes,
    missing_interpreter,
};

/// What:
/// `use crate::shadow_identity::VetRefusal;` imports the two shapes the check of the chosen program refuses in.
/// Why:
/// A refusal of a shadow has its own sentence and must not share the words for a program fault.
use crate::shadow_identity::VetRefusal;

/// What:
/// `const ENOEXEC: i32 = 8;` is the number the kernel answers with when a file is not a program it can start
/// ("Exec format error").
/// `i32` is the 32-bit signed integer the sibling kinds are numbered in (`u8`,
/// `u32`,
/// `i64`).
/// Why:
/// `std::io::ErrorKind` has no variant of its own for it
/// (`Error::from_raw_os_error(8).kind()` is `Uncategorized`),
/// so its arm is chosen by the number,
/// and the number is 8 on Linux (`asm-generic/errno-base.h`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENOEXEC = 8;
/// ```
const ENOEXEC: i32 = 8;

/// What:
/// `const ELF_MAGIC: &[u8] = b"\x7fELF";` is the four bytes every compiled program for this system begins with,
/// and `const SHEBANG_MAGIC: &[u8] = b"#!";` is the two bytes a script's first line begins with.
/// `&[u8]` is a borrowed slice of bytes (siblings:
/// `[u8; 4]`,
/// a fixed array,
/// and `Vec<u8>`,
/// a growable one).
/// Why:
/// The two shapes are what the sentence about a refused file names,
/// and a comparison written here spells each of them once.
const ELF_MAGIC: &[u8] = b"\x7fELF";
/// The first two bytes of a script,
/// which name the program that starts it.
const SHEBANG_MAGIC: &[u8] = b"#!";

/// What:
/// The reason a start did not happen:
/// the system's own refusal,
/// or the chosen file being this tool's own shadow.
/// Why:
/// The two need different words,
/// and only the system's refusal carries the kind and the number the causes are told apart by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StartFault = { kind: 'system'; error: Error } | { kind: 'shadow'; sentence: string };
/// ```
#[derive(Debug)]
pub enum StartFault {
    /// The system refused the start,
    /// and its own words are kept whole.
    System {
        /// The system's answer,
        /// with its kind and,
        /// when it has one,
        /// its own number.
        error: Error,
    },
    /// The file is a shadow,
    /// or a launcher that leads to one.
    Shadow {
        /// The sentence that says which shadow.
        sentence: String,
    },
}

/// What:
/// `impl From<VetRefusal> for StartFault` turns the start check's refusal into the reason this module describes.
/// Why:
/// The check refuses in the same two shapes,
/// so the caller converts once and prints the same parts for both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fromVetRefusal(refusal: VetRefusal): StartFault
/// ```
impl From<VetRefusal> for StartFault {
    /// Writes the system's error as it is,
    /// or the sentence about the shadow.
    fn from(refusal: VetRefusal) -> StartFault {
        return match refusal {
            // What:     `VetRefusal::NotOpened { error }` is the system's own answer, kind and text together.
            // Why:      Handed on as it is, so the line keeps what the system said.
            VetRefusal::NotOpened {
                error,
            } => StartFault::System {
                error,
            },
            // What:     `VetRefusal::LeadsToShadow { sentence }` is the sentence naming the shadow the file is or
            // leads to.
            // Why:      It is not a program fault, so it gets its own arm and its own advice.
            VetRefusal::LeadsToShadow {
                sentence,
            } => StartFault::Shadow {
                sentence,
            },
        };
    }
}

/// What:
/// `pub struct RefusedStart` is one start that did not happen,
/// with the two names the line has to carry:
/// the tool a person typed and the program the lookup chose.
/// Why:
/// The same fault reads differently for `rg` and for `find`,
/// and a person needs the path to act on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RefusedStart = { tool: string; program: string; fault: StartFault };
/// ```
#[derive(Debug)]
pub struct RefusedStart {
    /// The name the shadow was started under,
    /// which is the tool the person typed.
    pub tool: String,
    /// The program the PATH lookup chose.
    pub program: PathBuf,
    /// What went wrong.
    pub fault: StartFault,
}

/// What:
/// `impl RefusedStart` holds the one place that writes the parts a person reads.
/// Why:
/// The exec path and the spawn path meet the same faults,
/// and parts that differed between them would make one fault read as two.
impl RefusedStart {
    /// What:
    /// `pub fn parts(&self) -> Vec<String>` is the whole of what the shadow prints for this start,
    /// one part per line,
    /// in the order a person reads them:
    /// the tool,
    /// the program and the cause;
    /// what to check,
    /// when this crate knows a sentence for that cause;
    /// and what the exit status means.
    /// `Vec<String>` is a growable list of owned texts (its siblings are `&[String]`,
    /// a borrowed slice,
    /// and `[String; 3]`,
    /// a fixed array that cannot hold the two-part case).
    /// Why:
    /// This is the only text a person sees for a start that did not happen,
    /// so it is built once and printed by every arm and both start paths,
    /// and every caller then returns `EXEC_FAILED_EXIT_CODE`,
    /// which is the status the last part explains.
    /// The parts are answered apart rather than as one text with line breaks in it,
    /// because only the caller that prints knows which line ends are the notice's own
    /// (`package/mpm-shadow/cli/src/notices.rs`,
    /// `say_lines`).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function parts(refused: RefusedStart): string[] {
    ///   const cause = refused.fault.kind === 'shadow' ? refused.fault.sentence : refused.fault.error.message;
    ///   const parts = [`search-shadow: could not start \`${refused.tool}\` at ${refused.program}: ${cause}`];
    ///   const advice = adviceOf(refused);
    ///   if (advice !== undefined) parts.push(`search-shadow: what to do: ${advice}`);
    ///   parts.push(exitStatusPart(refused.tool));
    ///   return parts.map(shownOnOneLine);
    /// }
    /// ```
    pub fn parts(&self) -> Vec<String> {
        // What:     `cause` is the system's own words or the sentence about the shadow, and it stands in the first
        // part.
        // Why:      A fault this module cannot name keeps the system's words alone, so the part never claims a cause it
        // does not know.
        let cause: String = match &self.fault {
            // What:     `error.to_string()` is the system's own words, copied into an owned text.
            // Why:      They stand in the part exactly as the system wrote them.
            StartFault::System {
                error,
            } => error.to_string(),
            // What:     `sentence.clone()` duplicates the owned sentence, because the part owns its text.
            // Why:      The refusal it came from may be dropped before the caller prints this part.
            StartFault::Shadow {
                sentence,
            } => sentence.clone(),
        };
        // What:     `parts` is the list this function fills, one owned text per line a person reads; `Vec::new()`
        // starts it empty.
        // Why:      The count differs by cause: a fault no sentence knows prints no repair part.
        let mut parts: Vec<String> = Vec::new();
        // What:     `parts.push(...)` appends the first part: the tool a person typed, the program the lookup chose and
        // the cause.
        // Why:      A person needs both names to act on the part, and the cause is what says which fault happened.
        parts.push(shown_on_one_line(&format!(
            "search-shadow: could not start `{tool}` at {program}: {cause}",
            tool = self.tool,
            program = self.program.display(),
        )));
        // What:     `self.advice()` is the sentence that says what to check, or nothing when no cause was recognised.
        // Why:      A made-up sentence would name a cause nothing measured, so that case prints no repair part.
        if let Some(advice) = self.advice() {
            // What:     `parts.push(...)` appends the repair part, under the label the other shadows use for it.
            // Why:      `pnpm-shadow` and `mpm-shadow` print `what to do:` here, so one reading serves all of them.
            parts.push(shown_on_one_line(&format!(
                "search-shadow: what to do: {advice}"
            )));
        }
        // What:     `parts.push(...)` appends the last part: the sentence that says what the status means.
        // Why:      A person who meets `126` in a shell reads no reason for it anywhere else.
        parts.push(shown_on_one_line(&exit_status_part(&self.tool)));
        // What:     `parts` is the tail expression of this function, so it is handed back as its answer.
        // Why:      The caller prints each part on its own line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return parts;
        // ```
        return parts;
    }

    /// What:
    /// `pub fn say(&self)` writes every part of `parts()` to standard error,
    /// each as a line of its own.
    /// Why:
    /// Five places meet a refused start,
    /// and each part's line end belongs to this one writer rather than to each of them,
    /// so a path's own line break can never be mistaken for one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function say(refused: RefusedStart): void { for (const part of refused.parts()) console.error(part); }
    /// ```
    pub fn say(&self) {
        // What:     `for part in self.parts()` takes the parts one at a time, each an owned `String`.
        // Why:      Each part is written as the line it is, so no two parts share a line.
        for part in self.parts() {
            // What:     `eprintln!` writes the part and one line end to standard error.
            // Why:      Standard error is where a start that did not happen speaks, beside the tool's own failures.
            eprintln!("{part}");
        }
    }

    /// What:
    /// `fn advice(&self) -> Option<String>` is the sentence that says what to check,
    /// or nothing when no cause was recognised.
    /// Why:
    /// Each cause has its own words,
    /// and a shadow's words are not a program fault's words.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function advice(refused: RefusedStart): string | undefined
    /// ```
    fn advice(&self) -> Option<String> {
        return match &self.fault {
            // What:     A shadow is a program that would look for this tool again, so the advice is about PATH and
            // about the file that leads back to one.
            // Why:      Starting it would put a shadow where the real tool has to run.
            StartFault::Shadow {
                ..
            } => Some(format!(
                "Put the real `{tool}` before the shadows on PATH, or remove the program on PATH that leads back to a shadow",
                tool = self.tool,
            )),
            StartFault::System {
                error,
            } => self.system_advice(error),
        };
    }

    /// What:
    /// `fn system_advice(&self, error: &Error) -> Option<String>` chooses the sentence for the system's own answer:
    /// a program that is gone,
    /// a program whose interpreter or loader is missing,
    /// a permission,
    /// a file the kernel refuses,
    /// or nothing when this crate cannot tell.
    /// Why:
    /// `ErrorKind` names the first two only by their kind,
    /// and `ENOEXEC` has no kind at all,
    /// so both are read here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function systemAdvice(refused: RefusedStart, error: Error): string | undefined
    /// ```
    fn system_advice(
        &self,
        error: &Error,
    ) -> Option<String> {
        return match error.kind() {
            // What:     `NotFound` is one answer for two causes: the program is gone, or a file it names at its start
            // is gone.
            // Why:      The program's own path says which, one `stat` later.
            ErrorKind::NotFound => Some(self.missing_advice(error)),
            // What:     `PermissionDenied` is the system refusing this caller the right to start the file.
            // Why:      It has one sentence, about the rights to check.
            ErrorKind::PermissionDenied => Some(self.denied_advice()),
            // What:     Every other kind is read by the kernel's own number, and `ENOEXEC` is the file the kernel will
            // not start.
            // Why:      That refusal is a fault of the file itself, and the shell that used to hide it must not be
            // the thing a person sees.
            _ if error.raw_os_error() == Some(ENOEXEC) => Some(self.refused_file_advice()),
            _ => None,
        };
    }

    /// What:
    /// `fn missing_advice(&self, error: &Error) -> String` says which of the two causes an absence is:
    /// the program is gone from its path,
    /// or the program is there and the interpreter or loader it names is gone.
    /// Why:
    /// The program passed the lookup a moment earlier,
    /// so "no file exists there" may be false,
    /// and blaming the file a person can see is the fault this line was made to end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function missingAdvice(refused: RefusedStart, error: Error): string {
    ///   const present = fs.statSync(refused.program, { throwIfNoEntry: false });
    ///   if (!present) return `\`${refused.program}\` is no longer there (${error.message}): ...`;
    ///   return requirementAdvice(refused.program, error);
    /// }
    /// ```
    fn missing_advice(
        &self,
        error: &Error,
    ) -> String {
        // What:     `std::fs::metadata` is a `stat` of the path at this moment, which follows symlinks; `match` picks
        // the branch for the three answers it can give.
        // Why:      The race between the lookup and the start is exactly what this call sees: the file is either there
        // now or it is not.
        return match fs::metadata(&self.program) {
            // What:     `Err(absent)` with the kind `NotFound` is the system saying no file exists at that path.
            // Why:      That is the one case where a sentence about a gone program is true.
            Err(absent) if absent.kind() == ErrorKind::NotFound => {
                format!(
                    "`{program}` is no longer there ({error}): the PATH lookup found it a moment earlier, so something moved it between that lookup and this start, and there was nothing to start. Run the command again; a lookup that finds nothing at all says so instead, and if this part comes back, install the real `{tool}` again",
                    program = self.program.display(),
                    tool = self.tool,
                )
            }
            // What:     `Err(other)` is the system not answering, which is neither "there" nor "not there".
            // Why:      A sentence about a missing file would be false, so the line says what could not be checked.
            Err(other) => {
                format!(
                    "the program could not be looked at again ({other}), so what is missing could not be named: check that `{program}` is there and that you can reach it",
                    program = self.program.display(),
                )
            }
            // What:     `Ok(metadata)` is the file being there now, so the missing file is one the program names.
            // Why:      Its own bytes say which, and a compiled program has no first line to read it from.
            Ok(_) => self.requirement_advice(error),
        };
    }

    /// What:
    /// `fn requirement_advice(&self, error: &Error) -> String` names the interpreter or loader a present program
    /// needs and that is not there.
    /// Why:
    /// `execve` answers the same `ENOENT` for a missing script interpreter and for a missing dynamic linker,
    /// and only the program's bytes tell the reader which file to install.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function requirementAdvice(refused: RefusedStart, error: Error): string
    /// ```
    fn requirement_advice(
        &self,
        error: &Error,
    ) -> String {
        // What:     `missing_interpreter` reads the program's first bytes and answers which interpreter it names that
        // is not there, or that its own file says nothing this module can use.
        // Why:      The answer chooses between the two sentences a reader can act on.
        return match missing_interpreter(&self.program) {
            // What:     A script whose `#!` interpreter is not there.
            // Why:      The kernel hands the script to that program, so the program is the file to install.
            MissingInterpreter::Script {
                interpreter,
            } => format!(
                "`{program}` is there, but the interpreter its first line names (`{interpreter}`) is not ({error}): a script is started by that program, and this start found nothing to start it with. Install the interpreter its first line names, or install or upgrade `{tool}` again, which writes the whole file and its first line into place",
                program = self.program.display(),
                interpreter = interpreter.display(),
                tool = self.tool,
            ),
            // What:     A compiled program whose dynamic linker is not there.
            // Why:      That linker is the interpreter a compiled program names where a script has its `#!` line, and
            // the program cannot start without it.
            MissingInterpreter::DynamicLinker {
                linker,
            } => format!(
                "`{program}` is there, but the dynamic linker it names (`{linker}`) is not ({error}): a compiled program cannot start without it. Install or upgrade the package that provides `{linker}`, and install `{tool}` again if that linker belongs to its own install",
                program = self.program.display(),
                linker = linker.display(),
                tool = self.tool,
            ),
            // What:     The program's own file says nothing this module can use: the interpreter it names is there, or
            // the shadow may not read the file.
            // Why:      A sentence that named a file would be a guess, so this one says what it checked and what to do.
            MissingInterpreter::SaysNothing => format!(
                "`{program}` is there, so the missing file is one it needs at its start ({error}), and its own file says nothing this shadow can use: the interpreter it names is present, or the shadow may not read the file to name it. Install or upgrade `{tool}` again, which writes its whole file and the files it names into place",
                program = self.program.display(),
                tool = self.tool,
            ),
        };
    }

    /// What:
    /// `fn denied_advice(&self) -> String` is the sentence for a file this caller may not start.
    /// Why:
    /// The system's answer names the file and nothing to do,
    /// and a mode,
    /// a directory on the way and a `noexec` mount all produce the same answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function deniedAdvice(refused: RefusedStart): string {
    ///   return `You may not execute that file: ...`
    /// }
    /// ```
    fn denied_advice(&self) -> String {
        return format!(
            "You may not execute that file: check that its mode gives you an execute bit (`chmod u+x {program}` when it is yours), that every folder on the way to it lets you search it, and that the file system it sits on is not mounted with `noexec`, which refuses every program on it",
            program = self.program.display(),
        );
    }

    /// What:
    /// `fn refused_file_advice(&self) -> String` is the sentence for a file the kernel will not start
    /// (`ENOEXEC`).
    /// Why:
    /// The kernel's answer does not say whether the file is cut short,
    /// built for another machine or not a program at all,
    /// and the first bytes of the file say which of those it can be.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function refusedFileAdvice(refused: RefusedStart): string
    /// ```
    fn refused_file_advice(&self) -> String {
        // What:     `first_bytes` reads the first four bytes of the file, which is all this sentence needs; `Some` is
        // its present case.
        // Why:      The ELF magic and the `#!` line are the two shapes the kernel reads, and a file with neither is
        // not a program.
        let beginning: Option<Vec<u8>> = first_bytes(&self.program);
        // What:     `described` is the clause that says which shape the file has, and it is chosen by those bytes.
        // Why:      A reader who is told the file begins with the ELF magic knows to look for a cut-short download
        // rather than a wrong path.
        let described: String = match beginning {
            // What:     `Some(bytes)` is a file this shadow may read, so the shape comes from the bytes themselves.
            // Why:      Each shape has its own cause and its own repair.
            Some(bytes) if bytes.starts_with(ELF_MAGIC) => String::from(
                "it begins with the ELF magic, so it is a program that is cut short, damaged, or built for another machine's processor",
            ),
            Some(bytes) if bytes.starts_with(SHEBANG_MAGIC) => String::from(
                "it begins with a `#!` line, so that line does not name an interpreter the kernel accepts (it may be empty, or longer than the kernel allows)",
            ),
            Some(_) => String::from(
                "it is neither an ELF program nor a script with a `#!` line, so it is a text file or a download that stopped early",
            ),
            // What:     `None` is a file this shadow may not read, so the bytes cannot be named.
            // Why:      The sentence then says only what the refusal proves.
            None => String::from("this shadow may not read the file to say which shape it has"),
        };
        return format!(
            "The kernel refuses this file: {described}. Install or upgrade `{tool}` again, which writes a whole new copy into place; if `{program}` is not a program this tool installs, put the real `{tool}` back in its place",
            tool = self.tool,
            program = self.program.display(),
        );
    }
}

/// What:
/// `pub fn exit_status_part(tool: &str) -> String` is the last part every refused start ends with:
/// the sentence that says the command reports `126`,
/// the shell's convention for a program that was found and could not be started,
/// rather than a status of the tool's own,
/// and that nothing of the tool ran.
/// `&str` is a borrowed view of the tool's name and `String` the owned part this function answers
/// (siblings:
/// `&mut str`,
/// which nothing here needs,
/// and `Cow<str>`,
/// which would keep a borrowed case alive).
/// Why:
/// A person who meets the number in a shell reads no reason for it anywhere else.
/// `pnpm-shadow` prints this same sentence for the same event,
/// with its own program's name in the label and `pnpm` where this one names the tool the person typed,
/// so a person meets the same three parts whichever of the two shadows refuses
/// (`package/pnpm-shadow/cli/src/refused_start.rs`,
/// `the_message`).
/// The two other shadows this project ships do not print these parts yet (read 2026-12-07):
/// `cargo-shadow` prints its cause and then a status part of its own,
/// which says three things:
/// the number,
/// the shell convention,
/// and that nothing of the tool ran.
/// It names `cargo` where this one names the tool the person typed,
/// and it prints no repair part before them,
/// so every refusal of that shadow is two parts
/// (`package/cargo-shadow/cli/src/refused_start.rs`,
/// `printed`),
/// and `mpm-shadow` prints three parts for a start its launcher mode meets,
/// whose status part says the number and the shell convention and leaves out that nothing of the tool ran,
/// and a longer message of its own parts for a start its shadow mode meets,
/// with that same sentence indented and a separate part saying what completed
/// (`package/mpm-shadow/cli/src/start_failure.rs`,
/// `exit_status_sentence`).
/// A control reads the label,
/// the number and the tool's name out of the printed part itself,
/// and holds the part equal to this function's answer,
/// so neither the words nor the print can drift from the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function exitStatusPart(tool: string): string {
///   return `search-shadow: exit status: search-shadow exits with ${EXEC_FAILED_EXIT_CODE}, the shell convention for a program that was found but could not be started; the command you ran therefore reports ${EXEC_FAILED_EXIT_CODE}, not an exit status of \`${tool}\`'s own, and nothing of \`${tool}\` ran`;
/// }
/// ```
pub fn exit_status_part(tool: &str) -> String {
    // What:     `format!` fills the one sentence with the crate's own status constant and the tool's name.
    // Why:      The number stands once in `constants.rs`, so the part and the returned status cannot disagree.
    return format!(
        "search-shadow: exit status: search-shadow exits with {EXEC_FAILED_EXIT_CODE}, the shell convention for a program that was found but could not be started; the command you ran therefore reports {EXEC_FAILED_EXIT_CODE}, not an exit status of `{tool}`'s own, and nothing of `{tool}` ran"
    );
}

/// What:
/// `fn shown_on_one_line(text: &str) -> String` is `text` with a line break written as `\n` and a carriage return as
/// `\r`,
/// and every other character as itself.
/// `&str` is a borrowed view of the text and `String` an owned copy.
/// The siblings are `Vec<u8>`,
/// which would lose the characters,
/// and `Cow<str>`,
/// which would keep a borrowed case alive.
/// Why:
/// A part is one line of what a person reads,
/// and a path or the system's own words may hold a line break:
/// printed as it is,
/// that break would end the part's line,
/// and the rest of the path would read as a line of its own
/// (`package/mpm-shadow/cli/src/notices.rs`,
/// `say_lines`).
/// Only those two characters are spelled:
/// they are the ones that end or repaint a line,
/// and a tab changes neither.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shownOnOneLine = (text: string): string => text.replaceAll('\n', '\\n').replaceAll('\r', '\\r');
/// ```
fn shown_on_one_line(text: &str) -> String {
    // What:     `shown` is the text being built, and `String::with_capacity` sets aside room for at least as many
    // bytes as `text` holds.
    // Why:      One pass over the text builds the whole shown form, so the cost stays linear in its length.
    let mut shown: String = String::with_capacity(text.len());
    // What:     `text.chars()` walks the text one character at a time, so no character is cut in half.
    // Why:      Each character is copied or replaced on its own, which is what keeps the shown form readable.
    for character in text.chars() {
        // What:     `match` picks the branch by the character: the two that end or repaint a line get their two-letter
        // spelling, and `other` is every remaining character.
        // Why:      A break must stay shown without ending the line it stands in.
        match character {
            // What:     a line break becomes a backslash and an `n`, which the reader sees as the character it was.
            // Why:      Dropping it would name a different file, and keeping it would gain a line of its own.
            '\n' => shown.push_str("\\n"),
            // What:     a carriage return becomes a backslash and an `r`, for the same reason.
            // Why:      A carriage return repaints the line a terminal already showed.
            '\r' => shown.push_str("\\r"),
            // What:     `shown.push(other)` appends any other character as itself.
            // Why:      A name is read back by a person, so it stays spelled as it is.
            other => shown.push(other),
        }
    }
    // What:     `shown` is the tail expression, so it is the answer of this function.
    // Why:      The caller joins it into one part.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return shown;
    // ```
    return shown;
}
