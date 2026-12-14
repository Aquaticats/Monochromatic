//! A launcher can be refused while a tool or its interpreter is still being written.
//! Preserve the wait and the kernel error so a caller can distinguish this from the tool's own exit.

/// Escape non-printing characters in each diagnostic.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;
/// Status for a command found on disk that could not start.
use crate::constants::EXEC_FAILED_EXIT_CODE;
/// Identify both script interpreters and dynamic linkers.
use crate::named_interpreter::{
    NamedInterpreter,
    named_interpreter,
};
/// The measured retry attempt count, elapsed time and pauses.
use crate::start_retry::RetryTally;
/// Kernel error returned by the failed launch.
use std::io::Error;
/// A path may contain bytes that cannot be rendered directly.
use std::path::Path;

/// What:
/// The sentence naming the files a start of `program` needs before the program runs,
/// which is the program's own file and the interpreter its file names.
/// Why:
/// A compiled program has no first line,
/// so a sentence that says the interpreter is named there points the reader at a file the program does not
/// have;
/// the program's own bytes say which interpreter it names,
/// and the answer is read where it is written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function neededFiles(program: string): string
/// ```
fn needed_files(program: &Path) -> String {
    return match named_interpreter(program) {
        NamedInterpreter::Script {
            interpreter,
        } => format!(
            "the program itself, or the interpreter its first line names (`{}`)",
            shown_in_a_sentence(&interpreter)
        ),
        NamedInterpreter::DynamicLinker {
            linker,
        } => format!(
            "the program itself, or its dynamic linker (`{}`), which is the interpreter a compiled program names where a script has its `#!` line",
            shown_in_a_sentence(&linker)
        ),
        NamedInterpreter::NoInterpreter => "the program's own file, which is the only file that start needs: it is a compiled program and names no interpreter".to_string(),
        NamedInterpreter::Unknown => "the program itself, or the interpreter it names, which is the program after `#!` on a script's first line or a compiled program's dynamic linker".to_string(),
    };
}

/// What:
/// The cause and the remedy for a start the system refused because another process holds open for writing
/// a file this start needs,
/// for the program that was started.
/// Why:
/// `execve` refuses such a file (`ETXTBSY`),
/// and both the shadow mode and the launcher mode meet that refusal,
/// so the words live in one place and both say the same thing:
/// some process holds open for writing a file this start needs,
/// that file is the program itself or the interpreter the program names,
/// this tool cannot tell which process holds it or why,
/// and the same command works once the write has finished and left a whole program.
/// It never names a usual cause and never claims a replacement is in progress:
/// the refusal proves a write,
/// and nothing about who writes or why.
/// It says how often the start was already tried again and how long those pauses took,
/// which is what the advice to run the command again is read beside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function beingWrittenCauseAndRemedy(program: string, error: Error, retries: RetryTally): [string, string]
/// ```
pub fn being_written_cause_and_remedy(
    program: &Path,
    error: &Error,
    retries: &RetryTally,
) -> (String, String) {
    let needed: String = needed_files(program);
    // What:     `tried` is the sentence about the tries this start already made, or nothing when it made none.
    // Why:      The advice below says to run the command again, and a person has to read that beside the wait
    //           the tool already took.
    let tried: String = tried_again_note(retries);
    let cause: String = format!(
        "the system refused to start it because a file this start needs is open for writing by some other process ({error}): {needed}. chromapm cannot tell which process holds that file, or why it holds it{tried}"
    );
    let remedy: String = "run the same command again once that process has finished with the file: nothing of this command ran, so nothing has to be undone, and the start succeeds as soon as the file is free and whole. If a write was cut short, the file is a broken program or interpreter, and starting it again will not work: install or upgrade it again, which writes a whole new copy into place".to_string();
    return (cause, remedy);
}

/// What:
/// The sentence that says how often this start was tried again and how long those pauses took,
/// or nothing when it was not tried again.
/// Why:
/// The words for this cause tell a person to run the command again,
/// and the wait the tool already took is part of what that person has to know:
/// it is why the message came late,
/// and that the file was still open for writing when the budget ran out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function triedAgainNote(tally: RetryTally): string {
///   if (tally.refusals === 0) return '';
///   return `. The start was refused ${tally.refusals} times over ${tally.waited} ms after the first refusal, of which ${tally.paused} ms were the pauses it asked for (pauses that grow), and the file was still open for writing when that ran out.`;
/// }
/// ```
fn tried_again_note(tally: &RetryTally) -> String {
    if tally.refusals == 0 {
        return String::new();
    }
    return format!(
        ". The start was refused {} times over {} ms after the first refusal, of which {} ms were the pauses it asked for (pauses that grow), and the file was still open for writing when that ran out.",
        tally.refusals,
        tally.waited.as_millis(),
        tally.paused.as_millis()
    );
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
///   return `exit status: chromapm exits with ${EXEC_FAILED_EXIT_CODE}, the shell convention for a program that was found but could not be started; the command you ran therefore reports ${EXEC_FAILED_EXIT_CODE}, not an exit status of ${shownInASentence(program)}'s own`;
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
        "exit status: chromapm exits with {EXEC_FAILED_EXIT_CODE}, the shell convention for a program that was found but could not be started; the command you ran therefore reports {EXEC_FAILED_EXIT_CODE}, not an exit status of {shown}'s own"
    );
}
