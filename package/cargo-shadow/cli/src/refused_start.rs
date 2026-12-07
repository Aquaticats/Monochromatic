//! What:
//! What a start this crate could not make prints,
//! built in one place:
//! the cause the start found,
//! and the line that says what the exit status means.
//! Why:
//! Four places of the shadow mode report a start that did not happen,
//! and every one of them ends with `EXEC_FAILED_EXIT_CODE`.
//! Each printed the cause alone,
//! so a person who met `126` took it for an exit status of the cargo command's own,
//! and a script that keys on a status decided on a run that never happened.
//! The words about the status live here,
//! once,
//! so no site can print a part the others do not,
//! and a unit test can read them for both shapes a refusal comes in:
//! the sentence the start's check answers,
//! which no fixture reaches because the `PATH` lookup passes such a candidate over,
//! and the system's own answer,
//! which the kernel gives for a program it will not start.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // refused-start.ts
//! type RefusedStart =
//!   | { kind: 'the check refused'; sentence: string }
//!   | { kind: 'the system refused'; program: string; error: Error };
//! export function printed(refused: RefusedStart): string
//! ```

/// Imports the error the kernel's own refusal arrives as.
/// Why:
/// The shape of a start the system refused carries exactly that answer,
/// and its text is the part of the print the system wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No import: `Error` is the standard error type.
/// ```
use std::io::Error;

/// Imports the borrowed path type.
/// Why:
/// The system's answer names no program of its own,
/// so the print names the one the lookup chose,
/// lent by the caller for the moment the text is built.
/// (`PathBuf` and `std::ffi::OsStr` are the siblings:
/// the first owns a path the shadow only reads here,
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

/// What:
/// `pub enum RefusedStart<'a>` is one start that did not happen,
/// in the two shapes a start fails in:
/// the check refused the program it was given,
/// or the system refused to start it.
/// Why:
/// The two shapes do not carry the same evidence:
/// the check answers a sentence that names the program and what it found,
/// while the system answers an error that names no program at all.
/// Keeping the shape a value rather than a text means no site can print one shape's words for the other,
/// and the part about the exit status is the same for both,
/// because both callers return that same status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RefusedStart =
///   | { kind: 'the check refused'; sentence: string }
///   | { kind: 'the system refused'; program: string; error: Error };
/// ```
#[derive(Debug)]
pub enum RefusedStart<'a> {
    /// What:
    /// `RefusedByTheCheck { sentence }` is the shape of a start the check refused,
    /// and `sentence` is the answer the check gave:
    /// a file it could not open,
    /// a file that names this program itself,
    /// or a file that is,
    /// or leads to,
    /// a shadow.
    /// Why:
    /// The check's sentence already names the program and says what it found there,
    /// so this shape carries no path of its own and its print adds none.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'the check refused'; sentence: string }
    /// ```
    RefusedByTheCheck {
        /// The check's own sentence,
        /// lent for the moment the print is built.
        sentence: &'a str,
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
/// The four sites and the unit test all read the same words from here,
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
    /// and what the exit status means on the next.
    /// Why:
    /// This is the only text a person sees for a start that did not happen,
    /// so it is built once and printed by every site,
    /// and every site then returns `EXEC_FAILED_EXIT_CODE`,
    /// which the second line explains.
    /// An arm that ends with another status keeps its own words and does not come through here:
    /// the install step's message ends `1`,
    /// so it is no refused start and is printed where it is built (`src/cargo_run.rs`).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function printed(refused: RefusedStart): string {
    ///   return [theCause(refused), theStatusPart()].join('\n');
    /// }
    /// ```
    pub fn printed(&self) -> String {
        // What:     `the_cause(self)` is the line that says what happened, and `the_status_part()` is the line that
        //           says what this program's exit status means; `format!` puts the two on their own lines.
        // Why:      The cause differs by shape and the status part never does, so each is built by the call that owns
        //           its words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `${theCause(refused)}\n${theStatusPart()}`;
        // ```
        return format!("{}\n{}", self.the_cause(), the_status_part());
    }

    /// What:
    /// `fn the_cause(&self) -> String` is the first line of the print:
    /// the check's own sentence,
    /// or the sentence `cargo-shadow` writes around the system's answer.
    /// Why:
    /// A person reading the line has to know which file was chosen and what refused it,
    /// and only the check's sentence can say what the check found,
    /// while only this program can name the program the system refused.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function theCause(refused: RefusedStart): string {
    ///   return refused.kind === 'the check refused'
    ///     ? `cargo-shadow: ${refused.sentence}`
    ///     : `cargo-shadow: could not start ${refused.program}: ${refused.error}`;
    /// }
    /// ```
    fn the_cause(&self) -> String {
        // What:     `match self` reads the shape this start carries; each arm answers the line for that shape, so no
        //           arm falls through to another.
        // Why:      The check's words are already a whole sentence about the program, and the system's words are not.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (refused.kind) { case 'the check refused': ...; case 'the system refused': ... }
        // ```
        return match self {
            // What:     `RefusedByTheCheck { sentence }` is the check's sentence, printed behind this program's name.
            // Why:      The sentence names the program itself, so printing the path again would say it twice.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return `cargo-shadow: ${sentence}`;
            // ```
            RefusedStart::RefusedByTheCheck {
                sentence,
            } => format!("cargo-shadow: {sentence}"),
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
/// `pub fn refused_by_the_check(sentence: &str) -> i32` prints the whole text for a start the check refused and answers the
/// status that text explains.
/// Why:
/// The print and the status are one decision:
/// a site that printed this text and ended with another number would make the last line false,
/// and a site that returned this number without the text would leave a person reading `126` with no explanation.
/// Both live here,
/// so the six lines a site needs are one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusedByTheCheck(sentence: string): number { console.error(printed({ kind: 'the check refused', sentence })); return EXEC_FAILED_EXIT_CODE; }
/// ```
pub fn refused_by_the_check(sentence: &str) -> i32 {
    // What:     `eprintln!` writes the whole text and its newline to standard error, and `RefusedStart::RefusedByTheCheck`
    //           is the shape that carries the check's sentence.
    // Why:      Cargo's standard output has already gone out, or never will, and the line about a start that did not
    //           happen belongs beside the command's own diagnostics.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.error(printed({ kind: 'the check refused', sentence }));
    // ```
    eprintln!(
        "{}",
        RefusedStart::RefusedByTheCheck {
            sentence,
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
/// `pub fn refused_by_the_system(program: &Path, error: &Error) -> i32` prints the whole text for a start the kernel
/// refused and answers the status that text explains.
/// Why:
/// The same pair as the check's arm:
/// the system's answer,
/// the program the lookup chose,
/// and the number both lines speak of are printed and returned together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusedByTheSystem(program: string, error: Error): number { console.error(printed({ kind: 'the system refused', program, error })); return EXEC_FAILED_EXIT_CODE; }
/// ```
pub fn refused_by_the_system(
    program: &Path,
    error: &Error,
) -> i32 {
    // What:     `eprintln!` writes the whole text, and `RefusedStart::RefusedByTheSystem` is the shape that carries the
    //           path the lookup chose and the system's own answer.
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
