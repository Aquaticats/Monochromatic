//! What:
//!  The words of the three failures a read of native Git comes back with when its own status is not what answered,
//!  the end each of those words names,
//!  and the decision that says which words an answer of the wait calls for.
//! Why:
//!  Two ends stand over one read of native Git:
//!  the `/usr/bin/timeout --signal=KILL <seconds>` the command's own line carries,
//!  which ends Git and leaves a status naming the command and the bound,
//!  and the harness's own wait,
//!  which gives that line `REAPING` seconds more
//!  and answers `TimedOut` when it comes due first.
//!  That answer is the same whether the command the harness ended was already gone
//!  or still running,
//!  and only its `left_running` and its own sentence tell the two apart.
//!  Six controls of this target read that answer and ask it to name the command and the bound
//! (`doc/the-two-endings-of-a-bounded-read-of-native-git-and-what-each-promises-2026-12-08.md`),
//!  so one place writes each sentence and one place says which end a sentence names:
//!  a control that read an answer without saying which end produced it
//!  would say the product's own line had named its bound when the harness's own wait had.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const ending = theEndingAFailureNames(words.ofTheHarnessesCeiling(...)); // 'theHarnessesCeiling'
//! const promised = whatTheAnswerPromises(answer); // what a control may do with an answer of the wait
//! ```

/// The answer of a wait that met its ceiling,
/// read here for the two facts that decide what it promises.
use git_policy_cli::process::child_waited_for_within_a_ceiling::AtTheCeiling;
/// The directory a read of native Git ran in,
/// which every sentence here names.
use std::path::Path;

/// What:
///  The words that say the `timeout` in the command's own line ended the read,
///  after the command line and the directory.
/// Why:
///  A control reads this mark to know that the product's own bound answered,
///  and the sentence below holds these very words,
///  which the control of this file's own sentences holds it to.
pub const THE_LINES_OWN_TIMEOUT: &str = "was ended at its";

/// What:
///  The words a failure begins with when the harness's own wait ended the read.
/// Why:
///  The wait's ceiling is not the bound the command's line states,
///  and a reader of a failure has to know which of the two timers answered
///  before it can say what that failure proved.
pub const THE_HARNESSES_CEILING: &str = "the command line's own timeout did not answer first";

/// What:
///  The words a failure begins with when the harness's own wait came due on a command it could not end.
/// Why:
///  A command the kernel has not let go is still there,
///  and its failure must never read as one that says the command is gone.
pub const THE_HARNESS_COULD_NOT_END_IT: &str =
    "the command line's own timeout never answered and the harness could not end this read";

/// What:
///  The failure of a read the `timeout` in the command's own line ended,
///  whose status names the command and the bound.
/// Why:
///  One place writes this sentence,
///  so the words a control reads and the mark above cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lineEndedIt = (line: string, dir: string, bound: string): string =>
///   `native Git ${line} in ${dir} was ended at its ${bound} s bound: the control was waiting for Git to answer, ...`;
/// ```
pub fn the_lines_own_timeout_ended_this_read(
    line: &str,
    directory: &Path,
    bound: &str,
) -> String {
    // What: the sentence this support has written for a read the product's own bound ended, word for word.
    // Why:  controls of several modules read it, so its words are built in one place.
    return format!(
        "native Git {line} in {} {THE_LINES_OWN_TIMEOUT} {bound} s bound: the control was waiting for Git to answer, so no field of what it would have answered can be compared, and the run fails here naming it instead of holding the run",
        directory.display()
    );
}

/// What:
///  The failure of a read the harness's own wait ended at its ceiling,
///  after the kernel had already ended the command.
/// Why:
///  The wait answers no words of its own for this end,
///  so the command and the bound a control asks for are written here,
///  and the sentence says which of the two timers did not answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theHarnessesCeilingEndedIt = (line: string, dir: string, bound: string, grace: number): string =>
///   `${THE_HARNESSES_CEILING}: the harness ended this read at its ceiling, which is its ${bound} s bound and ${grace} s more ...`;
/// ```
pub fn the_harnesses_ceiling_ended_this_read(
    line: &str,
    directory: &Path,
    bound: &str,
    grace: std::time::Duration,
) -> String {
    // What: the three facts the product's sentence names, said by the timer that actually answered.
    // Why:  a control reading this failure still learns the command, the directory and the bound,
    //       and learns as well that the harness's wait, not the command's own line, ended the read.
    return format!(
        "{THE_HARNESSES_CEILING}: the harness ended this read at its ceiling, which is its {bound} s bound and {} s more given to a command the harness ended; the command it ran was {line}, in {}",
        grace.as_secs(),
        directory.display()
    );
}

/// What:
///  The failure of a read the harness's own wait came due on and could not end.
/// Why:
///  The command is still there,
///  so this failure says so,
///  and no control may read it as a command that ended naming its bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const couldNotEndIt = (line: string, dir: string, bound: string, grace: number): string =>
///   `${THE_HARNESS_COULD_NOT_END_IT}: the harness waited past its ceiling, ... and could not end the command ...`;
/// ```
pub fn the_harness_could_not_end_this_read(
    line: &str,
    directory: &Path,
    bound: &str,
    grace: std::time::Duration,
) -> String {
    // What: the words of a wait that failed, which name the command and the ceiling it was given.
    // Why:  a reader has to know that the harness stopped waiting and that the command is not gone.
    return format!(
        "{THE_HARNESS_COULD_NOT_END_IT}: the harness waited past its ceiling, which is its {bound} s bound and {} s more, and could not end the command, so it was left running and the kernel reaps it when the call it is in returns; the command it ran was {line}, in {}",
        grace.as_secs(),
        directory.display()
    );
}

/// What:
///  Which end of a bounded read a failure's words name.
/// Why:
///  The two ends promise different things:
///  one is the status the product's own `timeout` line left,
///  and the other is this harness giving up on a read whose command the kernel had already ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheEndingAFailureNames = 'theLinesOwnTimeout' | 'theHarnessesCeiling';
/// ```
#[derive(Debug, PartialEq, Eq)]
pub enum TheEndingAFailureNames {
    /// The `timeout` in the command's own line ended the read at its bound,
    /// and the status it left names the command and the bound.
    TheLinesOwnTimeout,
    /// The harness's own wait came due on a command the kernel had already ended,
    /// after that line's own timer had not answered.
    TheHarnessesCeiling,
}

/// What:
///  Which end of a bounded read `failure` names,
///  or nothing for words that name neither.
/// Why:
///  A control accepts a failure only where its words say which end answered:
///  words of neither end are a failure this support does not know how to read,
///  and the sentence of a wait that failed names neither end on purpose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ending = (failure: string): TheEndingAFailureNames | undefined =>
///   failure.includes(THE_HARNESSES_CEILING) ? 'theHarnessesCeiling'
///     : failure.includes(THE_LINES_OWN_TIMEOUT) ? 'theLinesOwnTimeout'
///     : undefined;
/// ```
pub fn the_ending_a_failure_names(failure: &str) -> Option<TheEndingAFailureNames> {
    // What: the harness's own ceiling, read first because its sentence is the longer one and holds no words of the other.
    // Why:  the two marks are told apart in one order, so a sentence that somehow held both answers alike every run.
    if failure.contains(THE_HARNESSES_CEILING) {
        return Some(TheEndingAFailureNames::TheHarnessesCeiling);
    }
    // What: the product's own `timeout` line, whose sentence names the command and then these words.
    // Why:  a failure that is neither is refused, which is what keeps a wait that failed from being read as an end.
    if failure.contains(THE_LINES_OWN_TIMEOUT) {
        return Some(TheEndingAFailureNames::TheLinesOwnTimeout);
    }
    return None;
}

/// What:
///  What the answer of a wait promises the control that reads it.
/// Why:
///  The three are the three things a control may do with such an answer:
///  read the words the answer carries itself,
///  read the words this support writes for an end that carries none,
///  or fail because the command was left running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatTheAnswerPromises = 'itsOwnWords' | 'onlyTheHarnessesWords' | 'aWaitThatFailed';
/// ```
#[derive(Debug, PartialEq, Eq)]
pub enum WhatTheAnswerPromises {
    /// The wait carried words of its own for the step,
    /// so its own sentence names what ended the read and a control reads that sentence.
    ItsOwnWords,
    /// The harness's own ceiling came due on a command the kernel had already ended,
    /// and the answer keeps no words:
    /// the command and the bound must come from the sentence this support writes.
    OnlyTheHarnessesWords,
    /// A wait that failed:
    /// the command was left running,
    /// or the answer is no ceiling of a wait at all.
    AWaitThatFailed,
}

/// What:
///  What the answer `error` of `wait_within` promises the control that reads it.
/// Why:
///  The wait answers `TimedOut` in three states,
///  and only the answer itself holds the facts that tell them apart:
///  whether the command was left running,
///  and whether the wait carried words of its own.
///  A read that failed for any other reason is no ceiling of a wait,
///  so it is a wait that failed as well.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const promised = (error: Error): WhatTheAnswerPromises => {
///   if (error.kind !== 'TimedOut') return 'aWaitThatFailed';
///   const reached = ceilingReachedIn(error);
///   if (reached === undefined || reached.leftRunning) return 'aWaitThatFailed';
///   return reached.sentence === undefined ? 'onlyTheHarnessesWords' : 'itsOwnWords';
/// };
/// ```
pub fn what_the_answer_promises(error: &std::io::Error) -> WhatTheAnswerPromises {
    // What: whether the wait ended at a ceiling at all, which is the one kind of answer a sentence is read for.
    // Why:  an answer of another kind is a failed read of the ending, and no words of this support can repair it.
    if error.kind() != std::io::ErrorKind::TimedOut {
        return WhatTheAnswerPromises::AWaitThatFailed;
    }
    // What: the cause the wait put in the error, which is where the two facts live.
    // Why:  `None` here is an answer of this kind that carries no ceiling, so there is no ending to say anything about.
    let ceiling: Option<&AtTheCeiling> = the_ceiling_reached_in(error);
    let Some(reached) = ceiling else {
        return WhatTheAnswerPromises::AWaitThatFailed;
    };
    // What: a command the harness's wait could not end.
    // Why:  it is still there, and no sentence of this support may say that it ended.
    if reached.left_running {
        return WhatTheAnswerPromises::AWaitThatFailed;
    }
    // What: the words a wait that carried the step's own ceiling writes.
    // Why:  an answer that names what ended the read is read as it stands, and this support writes nothing over it.
    if reached.sentence.is_some() {
        return WhatTheAnswerPromises::ItsOwnWords;
    }
    // What: the reading a whole run of 2026-12-08 met, in which the harness's own wait ended a command already gone.
    // Why:  the answer keeps no words, so the sentence above is the only one that can name the command and the bound.
    return WhatTheAnswerPromises::OnlyTheHarnessesWords;
}

/// What:
///  The ceiling answer inside an error,
///  when that answer is the error's cause.
/// Why:
///  The decision reads the kind first and then these two fields,
///  and the reader of a wait that failed reads the same cause,
///  so one place borrows it and no caller unwraps it twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ceilingReachedIn = (error: Error): AtTheCeiling | undefined =>
///   error.cause instanceof AtTheCeiling ? error.cause : undefined;
/// ```
pub fn the_ceiling_reached_in(error: &std::io::Error) -> Option<&AtTheCeiling> {
    // What: the cause the wait put inside the error, borrowed rather than taken.
    // Why:  the error's own display shows it, so this read never outlives the answer it was given.
    return error
        .get_ref()
        .and_then(|cause| return cause.downcast_ref::<AtTheCeiling>());
}

/// The controls of the words and the decision above:
/// the reading a real run met,
/// the same with words of its own,
/// a wait that left the command running,
/// an answer that is no ceiling of a wait,
/// and the sentences this support writes for the two ends and for a wait that failed.
#[cfg(test)]
#[path = "binary_support_native_git_command_failure_words_tests.rs"]
mod tests;
