//! What:
//!  What the answer of a wait that did not hand back a status promises the control that reads it.
//! Why:
//!  Two ends stand over one read of native Git:
//!  the `/usr/bin/timeout --signal=KILL <seconds>` the command's own line carries,
//!  which ends Git and leaves a status naming the command and the bound,
//!  and the harness's own wait, which gives that line `REAPING` seconds more
//!  and answers `TimedOut` when it comes due first.
//!  That answer is the same whether the command the harness ended was already gone
//!  or still running, and only its `left_running` and its own sentence tell the two apart.
//!  Six controls of this target read that answer and ask it to name the command and the bound
//!  (`doc/the-two-endings-of-a-bounded-read-of-native-git-and-what-each-promises-2026-12-08.md`),
//!  so the answer is read in one place,
//!  and a control that read it without saying which end produced it would say the product's own line
//!  had named its bound when the harness's own wait had.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Promise = 'its-own-words' | 'only-the-harnesses-words' | 'a-wait-that-failed';
//! const promised = (answer: Error): Promise => promiseOfTheAnswer(answer);
//! ```

/// What:
///  What the answer of a wait promises the control that reads it.
/// Why:
///  The three are the three things a control may do with such an answer:
///  read the words the answer carries itself,
///  read the words this support writes for an ending that carries none,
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
    /// the command was left running, or the answer is no ceiling of a wait at all.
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
    // What: the decision this support made before this round: every answer of a ceiling failed the read.
    // Why:  the sentence the six controls read named the command and the bound for both ends alike,
    //       so no control could tell the product's own line from the harness's own wait.
    return WhatTheAnswerPromises::AWaitThatFailed;
}

/// The controls of the decision above:
/// the reading a real run met,
/// the same with words of its own,
/// a wait that left the command running,
/// and an answer that is no ceiling of a wait.
#[cfg(test)]
#[path = "binary_support_native_git_command_failure_words_tests.rs"]
mod tests;
