//! What:
//! The message for a real `mpm` that could not be started.
//! Why:
//! The person sees only this text:
//! it must name the command they ran,
//! the program tried,
//! the stage,
//! the cause in
//! plain words,
//! the remedy,
//! the exit status the shadow returns and what had completed.
//!
//! The two reasons a start does not happen are the system's refusal
//! and the program being this tool's own shadow,
//! so the cause and the remedy are chosen by which one happened.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function describeStartFailure(failure: StartFailure): string
//! ```

/// Imports the owned operating-system text type.
use std::ffi::OsString;
/// Imports the error of a failed start.
use std::io::Error;
/// Imports the borrowed path type.
use std::path::Path;

/// The exit status of a start that failed before the real `mpm` ran,
/// which the message tells the reader to expect.
use crate::constants::{
    EXEC_FAILED_EXIT_CODE,
    SHADOWED_NAME,
};
/// The deepest nesting of shadow starts allowed,
/// and the variable the count rides in,
/// both named in the message about a nested start:
/// the figure is what the message refuses at,
/// and the variable is what a person acts on.
use crate::nesting::{
    MAX_NESTING,
    NESTING_ENV,
};
/// Every `mpm` the PATH lookup saw,
/// which a refusal of a shadow has to name.
use crate::real_binary::Lookup;
/// What the retry of a refused start did,
/// which the message reports.
use crate::start_retry::RetryReport;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The cause and the remedy of a start that did not happen,
/// one arm per kind of refusal,
/// and the two functions that choose them.
/// Why:
/// The arms are the words of the message,
/// and they change for their own reasons (a new refusal,
/// a new step that works);
/// keeping them beside the assembly would make one file of prose and structure.
mod cause_and_remedy;

/// What:
/// The `mpm` commands the PATH lookup read,
/// with why it took or passed over each,
/// and the message for a PATH that holds no real `mpm`.
/// Why:
/// Both messages that name those commands print the same list,
/// and that list is the shadow's own answer to a command a shell may not have.
mod path_commands;

/// What:
/// `pub use self::cause_and_remedy::being_written_cause_and_remedy;` hands out the shared words for a start
/// refused because a file it needs is being written.
/// Why:
/// The shadow mode and the launcher mode meet the same refusal,
/// and they name it through this module.
/// Both pass the program they start,
/// so the words say which interpreter that program names.
pub use self::cause_and_remedy::being_written_cause_and_remedy;
/// What:
/// `pub use self::path_commands::describe_missing_real_mpm;` hands out the message for a PATH with no real `mpm`,
/// and for a PATH that is not set at all.
/// Why:
/// `shim.rs` prints it,
/// and it names this module for the words of every message about a start.
pub use self::path_commands::describe_missing_real_mpm;

/// Everything the message needs to know.
pub struct StartFailure<'a> {
    /// The arguments `mpm` was run with (after the program name).
    pub outer: &'a [OsString],
    /// The program the shadow tried to start as the real `mpm`.
    pub program: &'a Path,
    /// Why the start did not happen.
    pub refusal: &'a StartRefusal,
    /// What the retrying did before giving up.
    pub retry: RetryReport,
    /// How many shadows sit above this one.
    pub depth: u32,
    /// Every `mpm` the PATH lookup saw,
    /// which a refusal of a shadow has to name:
    /// the list itself is printed,
    /// so no sentence has to send the reader to a command a shell may reject.
    pub lookup: &'a Lookup,
}

/// What:
/// `pub enum StartRefusal` says why a start did not happen:
/// the system answered the open or the start with an error,
/// or the program is this tool's own shadow,
/// or leads to one.
/// Why:
/// The two need different words.
/// A shadow's sentence carried inside an error of the kind "something else"
/// reached the arm for causes nothing has classified,
/// whose advice was to run the program by hand:
/// a shadow run by hand answers as a shadow and never shows the refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StartRefusal = { kind: 'system'; error: Error } | { kind: 'shadow'; sentence: string };
/// ```
#[derive(Debug)]
pub enum StartRefusal {
    /// The system's own answer to the open or the start.
    System {
        /// The error the system answered with,
        /// its kind whole.
        error: Error,
    },
    /// The program is this tool's own shadow,
    /// or a launcher record that leads to one.
    Shadow {
        /// The sentence naming the path and the shadow it is or leads to.
        sentence: String,
    },
}

/// What:
/// What a `StartRefusal` answers a caller that only wants an error to hand on.
/// Why:
/// `run_program` reports a start it could not make as an error and prints no message,
/// so it needs the refusal's contents as an error rather than as words.
impl StartRefusal {
    /// What:
    /// `pub fn into_error(self) -> Error` turns a refusal into the error
    /// a caller that reports failures as errors hands on.
    /// Why:
    /// `run_program` answers with an error and prints no message of its own,
    /// so the shadow's sentence becomes that error's text and keeps its words.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function intoError(refusal: StartRefusal): Error
    /// ```
    pub fn into_error(self) -> Error {
        return match self {
            StartRefusal::System {
                error,
            } => error,
            // What:     `Error::other(sentence)` builds an error of the kind `Other`, which carries no claim about the cause.
            // Why:      The sentence is the whole answer here, and no operating-system error describes it.
            StartRefusal::Shadow {
                sentence,
            } => Error::other(sentence),
        };
    }
}

/// Whether a character forces an argument to be quoted:
/// whitespace splits a word and a quote mark would end the quoting.
fn forces_quotes(character: char) -> bool {
    return character.is_whitespace() || character == '\'' || character == '"';
}

/// Characters after which an argument must be quoted to stay one word in the printed command line.
fn needs_quotes(argument: &str) -> bool {
    return argument.is_empty() || argument.chars().any(forces_quotes);
}

/// What:
/// The command line the person ran,
/// as they would type it:
/// `mpm`,
/// then each argument,
/// in single quotes when it holds a space or a quote.
/// Why:
/// The message must name the command,
/// and an argument with a space has to stay one argument to be recognizable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function commandLine(outer: string[]): string
/// ```
pub fn command_line(outer: &[OsString]) -> String {
    let mut text: String = String::from("mpm");
    for argument in outer {
        let lossy: String = argument.to_string_lossy().to_string();
        text.push(' ');
        if needs_quotes(&lossy) {
            text.push('\'');
            text.push_str(&lossy.replace('\'', "'\\''"));
            text.push('\'');
        } else {
            text.push_str(&lossy);
        }
    }
    return text;
}

/// The sentence about nesting,
/// which is a part of its own when shadows sit above this one and nothing at the top level.
fn nesting_note(depth: u32) -> Option<String> {
    if depth == 0 {
        return None;
    }
    // What: the part, which begins with the same two spaces every other part after the opening begins with.
    // Why: it is a line of its own in what a person reads, and the writer shows a line break inside a line as
    //  the two characters `\` and `n`, so the break this part used to start with cannot carry it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `  nesting: this mpm-shadow was started by another mpm-shadow (nesting level ${depth}); one shadow starting another is not the intended chain`;
    // ```
    return Some(format!(
        "  nesting: this mpm-shadow was started by another mpm-shadow (nesting level {depth}); one shadow starting another is not the intended chain"
    ));
}

/// What:
/// What the message says the program is,
/// which depends on how the start ended.
/// Why:
/// "The first `mpm` on PATH that is not this shadow" is exactly what the lookup chose
/// and exactly what the refused shadow is not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programNote(refusal: StartRefusal): string
/// ```
fn program_note(refusal: &StartRefusal) -> &'static str {
    return match refusal {
        StartRefusal::System {
            ..
        } => "the first `mpm` on PATH that is not this shadow",
        StartRefusal::Shadow {
            ..
        } => "the `mpm` the PATH lookup chose, which at the start was or led to a shadow",
    };
}

/// What:
/// The part that says what a start's status means when that start found its program and did not run it:
/// the number the tool returns,
/// the shell convention that number stands for,
/// and what the command therefore reports,
/// which is a number rather than a status of the program's own.
/// Why:
/// This is the one sentence a person has to read that number with,
/// because the number is this tool's own convention rather than the status of anything that ran;
/// the shadow mode prints it as a part of its message,
/// and a launcher mode that explained a refusal without it left its reader to take `126` for the status of
/// the tool's own failure.
/// One function holds the words,
/// so the two modes cannot drift apart.
/// The program is a parameter because the two modes start different ones:
/// the shadow mode starts the real `mpm`,
/// and a launcher starts whatever program its record names,
/// so a sentence that always said `mpm` named a program a launcher's failed start never touched.
/// `program: &Path` is a borrowed path,
/// the sibling of an owned `PathBuf` and of a `&str` of text:
/// the sentence shows it by the rule for a path in a line this tool prints,
/// and a `&str` would let a caller hand over text this crate never read as a path.
/// It carries the `exit status:` label and no indent:
/// the shadow mode indents every part it prints,
/// and the launcher mode puts the tool's name in front of every part it prints.
/// An arm that ends with another status prints none of it and keeps words of its own,
/// which is the rule `pnpm-shadow` states for its own message
/// (`package/pnpm-shadow/cli/src/refused_start.rs`,
/// `the_message`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function exitStatusSentence(program: string): string {
///   return `exit status: mpm-shadow exits with ${EXEC_FAILED_EXIT_CODE}, the shell convention for a program that was found but could not be started; the command you ran therefore reports ${EXEC_FAILED_EXIT_CODE}, not an exit status of ${shownInASentence(program)}'s own`;
/// }
/// ```
pub fn exit_status_sentence(program: &Path) -> String {
    // What:     The program as a printed sentence shows it, which is the text the last clause of the sentence names.
    // Why:      A path may hold a line break or a terminal escape, and this rule is what keeps such a character from
    //           ending the line it stands in or repainting the terminal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shown = shownInASentence(program);
    // ```
    let shown: String = shown_in_a_sentence(program);
    // What:     The one sentence, with the crate's own status constant and that shown program in it.
    // Why:      The number stands once in `constants.rs`, so the sentence and the returned status cannot disagree,
    //           and the program stands once here, so no caller can name a different one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `exit status: ... not an exit status of ${shown}'s own`;
    // ```
    return format!(
        "exit status: mpm-shadow exits with {EXEC_FAILED_EXIT_CODE}, the shell convention for a program that was found but could not be started; the command you ran therefore reports {EXEC_FAILED_EXIT_CODE}, not an exit status of {shown}'s own"
    );
}

/// What:
/// The message for a real `mpm` that could not be started:
/// the command that was run,
/// the program tried,
/// the stage,
/// the cause in plain words,
/// what to do,
/// the exit status and why,
/// and what had completed,
/// as one part per line,
/// in the order a person reads them.
/// Why:
/// The person sees only this text and must be able to act on it without reading the source,
/// and the parts are meant to be read apart,
/// so each part is a line of its own rather than one text with line breaks inside it:
/// only this module knows which breaks are the message's and which are a character of a path
/// (issue 6882).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function describeStartFailure(failure: StartFailure): string[]
/// ```
pub fn describe_start_failure(failure: &StartFailure) -> Vec<String> {
    let command: String = command_line(failure.outer);
    let (cause, remedy) = self::cause_and_remedy::cause_and_remedy(failure);
    let mut lines: Vec<String> = vec![
        format!("mpm-shadow: the real `mpm` could not be started, so `{command}` did not run."),
        format!("  command you ran: {command}"),
        format!(
            "  program it tried to start: {} ({})",
            shown_in_a_sentence(failure.program),
            program_note(failure.refusal)
        ),
        format!("  stage: starting the real `mpm` to run that command"),
    ];
    // What:     The nesting sentence, which is a line of its own when shadows sit above this one, and which is
    //           pushed first so that it stands beside the stage it describes.
    // Why:      A reader meets the stage and then the note about the chain that stage sits in; only after both does
    //           the cause of the failure follow, because the cause is about the program and not about the chain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nesting = nestingNote(failure.depth); if (nesting) lines.push(nesting);
    // ```
    let nesting: Option<String> = nesting_note(failure.depth);
    if let Some(nesting_part) = nesting {
        lines.push(nesting_part);
    }
    // What:     The cause of the failure, as the part after the stage and the note about the chain.
    // Why:      The note describes the stage, so the cause of the failed start comes after both of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push(`  cause: ${cause}`);
    // ```
    lines.push(format!("  cause: {cause}"));
    // What:     A refusal of a shadow is the one arm whose remedy names the `mpm` commands the lookup read.
    // Why:      The list is printed here, so no sentence has to send the reader to a command a shell may reject.
    if matches!(failure.refusal, StartRefusal::Shadow { .. }) {
        lines.extend(self::path_commands::commands_on_path(failure.lookup, true));
    }
    lines.push(format!("  what to do: {remedy}"));
    // What:     The third part, built by the one function that holds its words and indented like every part
    //           after the opening, naming the real `mpm` because that is the program this mode could not start,
    //           which `Path::new` lends as the path the sentence shows.
    // Why:      The launcher mode prints the same sentence for the same status with the program it could not
    //           start in it, so the words stand in one place and neither mode can drift from the other.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push(`  ${exitStatusSentence(SHADOWED_NAME)}`);
    // ```
    let status_part: String = exit_status_sentence(Path::new(SHADOWED_NAME));
    lines.push(format!("  {status_part}"));
    lines.push(format!(
        "  what completed: nothing of `{command}` ran, so nothing it would have installed or changed was; post-run cleanup did not run either, because no mpm command finished"
    ));
    // What:     The parts as one line each, which is the shape a person reads them in.
    // Why:      Joining them into one text would put the message's own breaks through the writer's escape
    //           of a line's characters, which is the defect issue 6882 names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return lines;
    // ```
    return lines;
}

/// What:
/// The message for a shadow that refuses to start `program` because too many shadows already sit above it.
/// Why:
/// A chain of shadows,
/// each taking the next for the real `mpm`,
/// grows until the host runs out of processes;
/// stopping it at a bound turns that into a short,
/// explained failure.
/// What the message has to say:
/// which variable carried the count,
/// what the count and the limit are,
/// and the way past it for a chain a person meant to run,
/// in the words the cap on a chain of starts uses
/// (`arrival_line`,
/// `src/shadow_identity/arrival_stops.rs`):
/// the inner command with that variable unset,
/// or the real program by its own path.
/// The parts come back one per line,
/// because they are meant to be read apart and a path inside one of them keeps its own line break
/// escaped (issue 6882).
/// Why the cause names no loop:
/// a chain of `mpm` starts that pass through programs in between reaches this count without any shadow
/// having mistaken another for the real `mpm`,
/// so a person told they have a loop would look for a fault that is not there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function describeNestingRefusal(outer: string[], program: string, depth: number, lookup: Lookup): string[]
/// ```
pub fn describe_nesting_refusal(
    outer: &[OsString],
    program: &Path,
    depth: u32,
    lookup: &Lookup,
) -> Vec<String> {
    let command: String = command_line(outer);
    // What:     `NESTING_ENV` is the variable the count came from, and `SHADOWED_NAME` the tool name this shadow runs as.
    // Why:      The variable is what a person unsets, and the tool name is what they look up on PATH.
    let variable: &str = NESTING_ENV;
    // What:     The parts built in the order a person reads them: the count and the bound, the cause, and the
    //           commands the lookup read.
    // Why:      The commands belong between the cause and the ways past the count, and each part is one line of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts: string[] = [opening, cause, ...commandsOnPath(lookup, true)];
    // ```
    let mut parts: Vec<String> = vec![
        // What:     The opening names the program it would have started, the command, the count and the limit.
        // Why:      A person has to know how deep the chain is and where the bound is before the ways out mean anything.
        format!(
            "mpm-shadow: refusing to start {} for `{command}`: this mpm-shadow was started by another mpm-shadow (nesting level {depth}, limit {limit}).",
            shown_in_a_sentence(program),
            limit = MAX_NESTING,
        ),
        // What:     The cause names the variable, its value and the limit, and says a chain this deep is what the count
        //           stops, whether or not any shadow mistook another for the real `mpm`.
        // Why:      The count is a count of nested `mpm` starts and not proof of a loop, and a person decides what to do
        //           from which of the two they have.
        format!(
            "  cause: the `{variable}` value this process inherited is {depth}, so {depth} mpm-shadow starts already sit above it, and this crate starts none at {limit}; a chain that deep is what this count stops, whether its starts came through programs in between or from a shadow that took a shadow for the real `{tool}`.",
            variable = variable,
            depth = depth,
            limit = MAX_NESTING,
            tool = SHADOWED_NAME,
        ),
    ];
    // What:     The commands the lookup read, one part per `mpm`, in the order it read them.
    // Why:      Seeing which `mpm` was taken and which was passed over is what lets a person repair the chain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // parts.push(...commandsOnPath(lookup, true));
    // ```
    parts.extend(self::path_commands::commands_on_path(lookup, true));
    // What:     The two ways past the count, in the words the cap on a chain of starts prints, and the repair for a
    //           chain that really is a loop.
    // Why:      A chain a person meant to run is not a fault to repair, and a stop a person cannot get past is a wall.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // parts.push(`  what to do: ...`);
    // ```
    parts.push(format!(
        "  what to do: when the chain is one you meant to run, start the inner command with that variable unset, as `env --unset={variable} <the command>`, or run the real `{tool}` by its own path, where no shadow stands in front of it; when the chain is a loop, put the real `{tool}` on PATH before every shadow of that name.",
        variable = variable,
        tool = SHADOWED_NAME,
    ));
    parts.push(format!(
        "  exit status: mpm-shadow exits with {EXEC_FAILED_EXIT_CODE}; nothing of `{command}` ran in this process, and the post-run cleanup did not run."
    ));
    // What:     The parts as one line each.
    // Why:      A part is what a person is meant to read as a unit, and a path inside one keeps its own break escaped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return parts;
    // ```
    return parts;
}
