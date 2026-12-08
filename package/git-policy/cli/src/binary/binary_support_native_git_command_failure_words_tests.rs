//! What:
//!  The controls of the decision in `binary_support_native_git_command_failure_words.rs`:
//!  the reading a real run met,
//!  the same reading with words of its own,
//!  a wait that left the command running,
//!  and an answer that is no ceiling of a wait.
//! Why:
//!  The reading a real run met is the one no control of this target can make on demand:
//!  a whole run of 2026-12-08 met it once in each of six controls,
//!  and the harness's own wait won against the command's own line there
//! (`doc/the-two-endings-of-a-bounded-read-of-native-git-and-what-each-promises-2026-12-08.md`).
//!  A control that fed the decision only the readings a quiet host makes would leave the state that lost
//!  a whole run of the executable's target unproved.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(promised(new TimedOutError({ leftRunning: false, sentence: undefined }))).toBe('onlyTheHarnessesWords');
//! ```

/// The decision these controls are of, and what it answers.
use super::what_the_answer_promises;
use super::WhatTheAnswerPromises;
/// The answer of a wait that met its ceiling, built here the way the wait itself builds it.
use git_policy_cli::process::child_waited_for_within_a_ceiling::AtTheCeiling;

/// What:
///  The answer of a wait that ends at its ceiling and finds the command already gone,
///  as `wait_within` answers it
///  (`src/process/child_waited_for_within_a_ceiling.rs:211` to `:217`, read on this branch).
/// Why:
///  The words this support writes for that ending are written for this reading,
///  so one place builds it and every control that needs it reads the same answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ceilingMetOnACommandAlreadyGone = (): Error => new TimedOutError({ leftRunning: false, sentence: undefined });
/// ```
fn ceiling_met_on_a_command_already_gone() -> std::io::Error {
    // What: the error the wait hands back, with `TimedOut` as its kind and its own answer of a ceiling as its cause.
    // Why:  the decision reads the kind first and then the cause, so the control feeds both as the wait writes them.
    return std::io::Error::new(
        std::io::ErrorKind::TimedOut,
        AtTheCeiling {
            left_running: false,
            sentence: None,
        },
    );
}

/// What:
///  A read the harness's own wait ended fails,
///  and the decision says the command and the bound must come from this support's own words.
/// Why:
///  This is the reading six controls of the executable's target met in one whole run of 2026-12-08,
///  and a decision that called it a wait that failed would report a read that had ended as a read that hung.
#[test]
fn a_ceiling_the_harness_met_on_a_command_the_kernel_already_ended_asks_for_the_harnesses_words() {
    // What: the reading a whole run met, handed to the decision.
    // Why:  the control names the reading rather than the state it expects, so the two are read side by side.
    let answer: std::io::Error = ceiling_met_on_a_command_already_gone();
    assert_eq!(
        what_the_answer_promises(&answer),
        WhatTheAnswerPromises::OnlyTheHarnessesWords,
        "a wait whose ceiling came due on a command the kernel had already ended is a read that ended, so its words must name the command and the bound, and the state a whole run of 2026-12-08 met is {answer:?}"
    );
}

/// What:
///  A read the wait ended with words of its own is read as those words.
/// Why:
///  A wait that carried the step's own sentence names what ended the read itself,
///  so this support writes no second sentence over it.
#[test]
fn a_ceiling_whose_answer_keeps_words_of_its_own_is_read_as_those_words() {
    // What: the same reading as the control above, with the sentence a wait that carried the step's own ceiling writes.
    // Why:  the sentence is the whole difference between the two readings, so the control holds only that apart.
    let answer: std::io::Error = std::io::Error::new(
        std::io::ErrorKind::TimedOut,
        AtTheCeiling {
            left_running: false,
            sentence: Some(String::from(
                "git status did not answer within 30 seconds, the longest a read-only query of this wrapper waits, and was ended",
            )),
        },
    );
    assert_eq!(
        what_the_answer_promises(&answer),
        WhatTheAnswerPromises::ItsOwnWords,
        "an answer that keeps words of its own is read as those words, and this one is {answer:?}"
    );
}

/// What:
///  A wait that left the command running is a wait that failed, and no words of this support excuse it.
/// Why:
///  A command the kernel has not let go is still there,
///  and a failure that said only that it was ended would say the opposite of what happened
///  (`src/process/child_waited_for_within_a_ceiling.rs:223` to `:229`).
#[test]
fn a_ceiling_that_left_the_command_running_is_a_wait_that_failed() {
    // What: the answer of a wait whose signal could not end the command, as the wait itself writes it.
    // Why:  the control holds the fact apart from the sentence, so the decision cannot pass on words a wait never wrote.
    let answer: std::io::Error = std::io::Error::new(
        std::io::ErrorKind::TimedOut,
        AtTheCeiling {
            left_running: true,
            sentence: None,
        },
    );
    assert_eq!(
        what_the_answer_promises(&answer),
        WhatTheAnswerPromises::AWaitThatFailed,
        "a command that was left running is a wait that failed, and this one is {answer:?}"
    );
}

/// What:
///  An answer of another kind is a wait that failed as well.
/// Why:
///  A wait that could not read its child's ending holds no ceiling and no words about one,
///  so nothing of this support can say what ended the read.
#[test]
fn an_answer_that_is_no_ceiling_of_a_wait_is_a_wait_that_failed() {
    // What: the error a wait that cannot read its child's ending hands back, whose kind no sentence of this support is written for.
    // Why:  the control holds the kind apart from the three readings above, so the decision reads the kind and not only the cause.
    let answer: std::io::Error =
        std::io::Error::new(std::io::ErrorKind::Interrupted, "the ending of the command cannot be read");
    assert_eq!(
        what_the_answer_promises(&answer),
        WhatTheAnswerPromises::AWaitThatFailed,
        "an answer that is no ceiling of a wait is a wait that failed, and this one is {answer:?}"
    );
}
