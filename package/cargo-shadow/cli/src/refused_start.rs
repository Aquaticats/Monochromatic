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
//! Each shadow of this repository says what its own refused start prints in its own README;
//! this module's doc says this crate's alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // refused-start.ts
//! type RefusedStart =
//!   | { kind: 'the check refused'; program: string; refusal: VetRefusal }
//!   | { kind: 'the system refused'; program: string; error: Error };
//! export function printed(refused: RefusedStart): string
//! ```

/// Imports the error the kernel's own refusal arrives as,
/// and its family of failure,
/// which the check's own open is read by.
/// Why:
/// The shape of a start the system refused carries exactly that answer,
/// and its text is the part of the print the system wrote;
/// a file the check could not open is repaired by the sentence its family chooses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Error, ErrorKind } from 'node:fs';
/// ```
use std::io::{
    Error,
    ErrorKind,
};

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
/// The type is the shared one every shadow crate judges a start by
/// (`src/shadow_identity/vetted_program.rs`),
/// so the check and the words for its answers cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VetRefusal } from './shadow_identity';
/// ```
use crate::shadow_identity::VetRefusal;

/// What:
/// `impl std::error::Error for VetRefusal {}` makes the shared refusal a failed value this crate can carry.
/// Why:
/// The spawn path hands its failure back as one `std::io::Error`,
/// and that error keeps the refusal itself as the value it was built around,
/// so the print asks the error what it carries instead of reading its words back
/// (`src/shim_running_the_program.rs`,
/// `run_program`).
/// The type lives in the shared folder this round must not change,
/// so the promise is stated here,
/// where the downcast that uses it lives;
/// a later round can move it beside the type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class VetRefusal extends Error {}
/// ```
impl std::error::Error for VetRefusal {}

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
///   | { kind: 'the check refused'; program: string; refusal: VetRefusal }
///   | { kind: 'the system refused'; program: string; error: Error };
/// ```
#[derive(Debug)]
pub enum RefusedStart<'a> {
    /// What:
    /// `RefusedByTheCheck { program, refusal }` is the shape of a start the check refused,
    /// with the program the lookup chose,
    /// and `refusal`,
    /// what the check found:
    /// a file it could not open,
    /// or a file that is,
    /// or leads to,
    /// a shadow.
    /// Why:
    /// What the check found is what chooses the sentence about what to do,
    /// and the open's own answer names no file:
    /// `No such file or directory (os error 2)` is the whole text of a file that went,
    /// so the print has to name the program the lookup chose for the reader to know which file refused.
    /// The sentence about a shadow names that program itself,
    /// so that arm prints the refusal alone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'the check refused'; program: string; refusal: VetRefusal }
    /// ```
    RefusedByTheCheck {
        /// The path the lookup chose,
        /// lent for the moment the print is built.
        program: &'a Path,
        /// What the check found,
        /// lent for the moment the print is built.
        refusal: &'a VetRefusal,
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
    /// An arm that ends with another status keeps its own words and does not come through here.
    /// The install step's own start failure is that case:
    /// its message is built in `src/cargo_run.rs` and printed by the caller that meets the failure
    /// (`src/shim.rs`,
    /// `src/commands.rs` and `src/shadow_update.rs`),
    /// and what the run ends with is that step's to decide,
    /// not this status part's.
    /// The step's operational failure warns for a command of `INSTALL_STEP_VERBS`,
    /// and the command then runs with `--locked`,
    /// so the run ends with a status of that command's own.
    /// The choice lives in `src/install_step.rs` and `src/shim.rs`;
    /// `cargo update`,
    /// `cargo-shadow install` and `cargo-shadow update` have no such command and end `1` on the same failure.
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
    /// (`crate::shadow_identity::VetRefusal`).
    /// Resolving it once means each sentence is chosen by the state that is really there,
    /// and the check's refusal never prints as the kernel's,
    /// which named the path twice and offered a repair the state does not have
    /// (`package/cargo-shadow/cli/doc/second-pass-read-of-0.1.5-alpha.37-and-alpha.38-of-2026-12-07.md`,
    /// L-1).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function theStart(refused: RefusedStart): RefusedStart {
    ///   if (refused.kind === 'the system refused') { const refusal = theChecksRefusalInside(refused.error); if (refusal) return { kind: 'the check refused', program: refused.program, refusal }; }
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
                program,
                refusal,
            } => RefusedStart::RefusedByTheCheck {
                program,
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
    /// with the program's path where that answer carries none,
    /// or the sentence `cargo-shadow` writes around the system's answer.
    /// Why:
    /// A person reading the line has to know which file was chosen and what refused it,
    /// and only the check's answer can say what the check found,
    /// while only this program can name the program the system refused.
    /// The check's answer about a shadow names the path itself,
    /// and the check's answer about an open failure does not,
    /// so the path is added for the second and not for the first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function theCause(refused: RefusedStart): string {
    ///   return refused.kind === 'the check refused'
    ///     ? theCauseOfARefusedCheck(refused.program, refused.refusal)
    ///     : `cargo-shadow: could not start ${refused.program}: ${refused.error}`;
    /// }
    /// ```
    fn the_cause(&self) -> String {
        // What:     `match self` reads the shape this start carries; each arm answers the line for that shape, so no
        //           arm falls through to another.
        // Why:      The check's answer about a shadow is already a whole sentence about the program, and the others
        //           are not.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (refused.kind) { case 'the check refused': ...; case 'the system refused': ... }
        // ```
        return match self {
            // What:     `RefusedByTheCheck { program, refusal }` is the check's answer, printed by the function that
            //           knows which of its arms names the program itself.
            // Why:      The open's answer names no file, so the path is added there and only there.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return theCauseOfARefusedCheck(program, refusal);
            // ```
            RefusedStart::RefusedByTheCheck {
                program,
                refusal,
            } => the_cause_of_a_refused_check(program, refusal),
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
                ..
            } => the_what_to_do_after_the_check_refused(refusal),
            RefusedStart::RefusedByTheSystem {
                program,
                error,
            } => what_to_do::the_what_to_do_after_the_system_refused(program, error),
        };
        return format!("cargo-shadow: what to do: {what_to_do}");
    }
}

/// What:
/// `fn the_cause_of_a_refused_check(program: &Path, refusal: &VetRefusal) -> String` is the first line for a start the
/// check refused.
/// Why:
/// The check answers a shadow in a sentence that names the program itself,
/// and an open failure in the system's own words,
/// which name no program at all;
/// a person who reads `No such file or directory (os error 2)` alone cannot tell which file refused.
/// So the path is printed for the second arm and not for the first,
/// and that arm says the check could not open the file,
/// which tells it apart from a start the kernel refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theCauseOfARefusedCheck(program: string, refusal: VetRefusal): string {
///   return refusal.kind === 'leads-to-shadow' ? `cargo-shadow: ${refusal.sentence}` : `cargo-shadow: the check could not open ${program}: ${refusal.error}`;
/// }
/// ```
fn the_cause_of_a_refused_check(
    program: &Path,
    refusal: &VetRefusal,
) -> String {
    // What:     `match refusal` takes the two states the check answers apart, and each arm answers its own first line.
    // Why:      Only the shape says whether the words name the program already.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (refusal.kind) { case 'leads-to-shadow': ...; case 'not-opened': ...; }
    // ```
    return match refusal {
        // What:     `VetRefusal::LeadsToShadow { sentence }` names the program and the shadow it is or leads to.
        // Why:      Printing the path again would say it twice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'leads-to-shadow': return `cargo-shadow: ${refusal.sentence}`;
        // ```
        VetRefusal::LeadsToShadow {
            ..
        } => format!("cargo-shadow: {refusal}"),
        // What:     `VetRefusal::NotOpened { error }` is the system's own answer, which names no file.
        // Why:      The reader needs the path the lookup chose to look at the file that refused, and the words say
        //           which check refused it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'not-opened': return `cargo-shadow: the check could not open ${program}: ${refusal.error}`;
        // ```
        VetRefusal::NotOpened {
            ..
        } => format!(
            "cargo-shadow: the check could not open {}: {refusal}",
            program.display()
        ),
    };
}

/// What:
/// `fn the_what_to_do_after_the_check_refused(refusal: &VetRefusal) -> String` is the repair for a start this
/// program's own check refused.
/// Why:
/// The check answers two states,
/// and each has its own way out:
/// a shadow on `PATH` is removed or passed over,
/// while a file this account may not open is a mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWhatToDoAfterTheCheckRefused(refusal: VetRefusal): string {
///   switch (refusal.kind) {
///     case 'not-opened': return refusal.error.kind === 'not-found' ? gone() : refusal.error.kind === 'permission-denied' ? mode() : systemAnswer(refusal.error);
///     default: return `put the real \`cargo\` before the shadows on PATH, ...`;
///   }
/// }
/// ```
fn the_what_to_do_after_the_check_refused(refusal: &VetRefusal) -> String {
    // What:     `match refusal` takes what the check found apart by its shape, and the `NotOpened` arm asks the open's
    //           own family of failure for the rest.
    // Why:      A file the check could not open and a file that is a shadow are repaired by different commands, and only
    //           the shape says which state this is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (refusal.kind) { case 'not-opened': ...; case 'leads-to-shadow': ...; }
    // ```
    return match refusal {
        // What:     `VetRefusal::NotOpened { error }` is the file the check could not open, and its family decides
        //           whether the file has gone, is denied to this account, or answered something else.
        // Why:      The three are repaired differently: a run again, a mode, or the fault the system named.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'not-opened': return error.kind === 'not-found' ? goneByTheCheck() : error.kind === 'permission-denied' ? notOpened() : systemAnswer(error);
        // ```
        VetRefusal::NotOpened {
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
        // What:     `VetRefusal::LeadsToShadow { .. }` is a file that is,
        //           or leads to,
        //           a shadow of the tool.
        // Why:      That is the state a person repairs on `PATH`, and the sentence names both repairs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'leads-to-shadow': return 'put the real `cargo` before the shadows on PATH, ...';
        // ```
        VetRefusal::LeadsToShadow {
            ..
        } => format!(
            "put the real `{SHADOWED_NAME}` before the shadows on PATH, or remove the program on PATH that is or leads to a shadow, then run the command again"
        ),
    };
}

/// What:
/// `fn the_status_part() -> String` is the line that says what the exit status of a refused start means.
/// Why:
/// `126` is the shell's convention for a program that was found and could not be started,
/// which says nothing about the cargo command a person typed:
/// a script that read the number as cargo's own decided on a run that never happened.
/// The words follow `pnpm-shadow`'s for the same event
/// (`package/pnpm-shadow/cli/src/refused_start.rs`,
/// the format string of `the_message`),
/// as they stood when this function was written;
/// what each shadow prints today is in its own README.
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
///   return refusal ? { kind: 'the check refused', program, refusal } : { kind: 'the system refused', program, error };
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
    // if (refusal) return { kind: 'the check refused', program, refusal };
    // ```
    if let Some(refusal) = the_checks_refusal_inside(error) {
        // What:     That refusal in the shape that prints the check's words, which is this call's answer.
        // Why:      One builder for those words, whichever site reached them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'the check refused', program, refusal };
        // ```
        return RefusedStart::RefusedByTheCheck {
            program,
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
/// `fn the_checks_refusal_inside(error: &Error) -> Option<&VetRefusal>` answers the check's refusal an error carries,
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
/// function theChecksRefusalInside(error: Error): VetRefusal | undefined {
///   const carried = error.cause;
///   return carried instanceof VetRefusal ? carried : undefined;
/// }
/// ```
fn the_checks_refusal_inside(error: &Error) -> Option<&VetRefusal> {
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
        // What:     `value.downcast_ref::<VetRefusal>()` asks whether the value behind the trait object is the check's
        //           refusal, and answers a loan to it in the present case.
        // Why:      Nothing is read back out of a text to guess where it came from.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return value instanceof VetRefusal ? value : undefined;
        // ```
        return value.downcast_ref::<VetRefusal>();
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
/// `pub fn refused_by_the_check(program: &Path, refusal: &VetRefusal) -> i32` prints the whole text for a start the
/// check refused and answers the status that text explains.
/// Why:
/// The print and the status are one decision:
/// a site that printed this text and ended with another number would make the last line false,
/// and a site that returned this number without the text would leave a person reading `126` with no explanation.
/// Both live here,
/// so the six lines a site needs are one call.
/// The path is the one the lookup chose,
/// because the check's answer about an open failure names no file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusedByTheCheck(program: string, refusal: VetRefusal): number { console.error(printed({ kind: 'the check refused', program, refusal })); return EXEC_FAILED_EXIT_CODE; }
/// ```
pub fn refused_by_the_check(
    program: &Path,
    refusal: &VetRefusal,
) -> i32 {
    // What:     `eprintln!` writes the whole text and its newline to standard error, and `RefusedStart::RefusedByTheCheck`
    //           is the shape that carries what the check found.
    // Why:      Cargo's standard output has already gone out, or never will, and the line about a start that did not
    //           happen belongs beside the command's own diagnostics.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.error(printed({ kind: 'the check refused', program, refusal }));
    // ```
    eprintln!(
        "{}",
        RefusedStart::RefusedByTheCheck {
            program,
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
/// (`VetRefusal`),
/// which a shell that prints the check's words as the kernel's would name the program twice
/// (`package/cargo-shadow/cli/src/shim_running_the_program.rs`,
/// the spawn path's `run_program`).
/// Both are starts that did not happen,
/// so both print the three parts,
/// and the shape the error carries is what chooses the words:
/// `RefusedStart::printed` resolves it,
/// so this site names no shape at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusedByTheSystem(program: string, error: Error): number {
///   const refusal = error.cause instanceof VetRefusal ? error.cause : undefined;
///   if (refusal) return refusedByTheCheck(program, refusal);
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

/// What:
/// `pub fn everything_the_start_needs_is_there(program: &Path) -> bool` answers whether the program,
/// the loader it names and the working folder all stand.
/// Why:
/// A start that failed with `No such file or directory` although all of them stand is tried once more,
/// and the reading that decides that is the same reading that chooses the sentence if it fails again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function everythingTheStartNeedsIsThere(program: string): boolean
/// ```
pub fn everything_the_start_needs_is_there(program: &Path) -> bool {
    // What:     `what_to_do::the_missing_thing(program)` answers nothing when the working folder is there,
    //           the program is there and executable,
    //           and the interpreter or loader it names is there or it names none.
    // Why:      That one reading chooses both the retry and the sentence that says all stand.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return theMissingThing(program) === undefined;
    // ```
    return what_to_do::the_missing_thing(program).is_none();
}

/// What:
/// `pub fn the_line_that_says_the_start_is_tried_once_more(program: &Path) -> String` is the line printed before
/// that one retry.
/// Why:
/// A person reads that the start is tried again because everything it needs stands,
/// instead of a refusal saying a loader is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theLineThatSaysTheStartIsTriedOnceMore(program: string): string
/// ```
pub fn the_line_that_says_the_start_is_tried_once_more(program: &Path) -> String {
    // What:     `what_to_do::the_line_that_says_it_tries_once_more(program)` builds that line from the same reading.
    // Why:      The line and the retry it announces are chosen by one reading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return theLineThatSaysItTriesOnceMore(program);
    // ```
    return what_to_do::the_line_that_says_it_tries_once_more(program);
}

/// What:
/// `mod what_to_do;` declares the arms that repair each state the kernel answers,
/// in `src/refused_start/what_to_do.rs`.
/// Why:
/// The reading of a program's first line and the sentences that use it belong together,
/// and they are the half of this subject that keeps the file under the code-line limit.
/// The parent module calls them,
/// so the print a person reads is the one it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import ... from './refused_start/what_to_do.ts';
/// ```
mod what_to_do;

/// What:
/// `mod the_loader_the_program_names;` declares the reader of a compiled program's interpreter entry,
/// in `src/refused_start/the_loader_the_program_names.rs`.
/// Why:
/// The loader path a missing-loader sentence names is read from the program itself,
/// and that reading is the half of this subject that keeps the file under the code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import ... from './refused_start/the-loader-the-program-names.ts';
/// ```
mod the_loader_the_program_names;
