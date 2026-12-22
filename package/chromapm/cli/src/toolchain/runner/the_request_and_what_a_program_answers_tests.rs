//! What:
//! Unit tests of the request,
//! of what a caller reads out of an outcome,
//! and of the sentences an ended question produces:
//! the one a person reads for each state,
//! and the copy of it in `README.md`.
//! Why:
//! The state a program ends in is what tells an ended question from an answer,
//! so the words a person reads for each state are the behaviour these controls hold,
//! and a copy of those words that no control compares drifts the moment the code's words change.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-request-and-what-a-program-answers-tests.ts
//! test('failure text falls back to standard output', () => { ... });
//! ```

/// Imports what these controls use from `super`:
/// the request,
/// the real runner that answers it,
/// the seam it implements,
/// the two figures a sentence is held against,
/// and the state a program ends in.
use super::{
    ProcessRunner,
    RunRequest,
    Runner,
    THE_BOUND_ON_ENDING_A_PROGRAM,
    THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS,
    TheEndOfAProgram,
};

#[test]
fn failure_text_falls_back_to_standard_output() {
    let outcome = ProcessRunner.run(&RunRequest::new("sh", &["-c", "echo only-out; exit 1"]));
    assert_eq!(outcome.failure_text(), "only-out");
}

/// What:
/// The sentence a person reads when the stop did not end the program says so,
/// and the sentence for a stop that did says nothing about it.
/// Why:
/// The words are the whole of what a person has when a run stops answering,
/// and a sentence that promised an end that did not come would be false in exactly that state.
#[test]
fn the_deadline_sentence_says_whether_the_stop_was_answered() {
    let request: RunRequest =
        RunRequest::new("rustup", &["which", "--toolchain", "nightly", "rustc"])
            .with_deadline(THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS);
    // What:
    // the two stopped states,
    // one with a status the system gave and one without.
    // Why:
    // The difference between the two sentences is the one fact the states carry.
    // In TS you'd write (pseudocode):
    // ```ts
    // const answered = { kind: 'stopped-at-the-deadline', waited: THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS };
    // const unanswered = { kind: 'still-running-after-the-stop', waited: 600, stoppedFor: 100 };
    // ```
    let answered: TheEndOfAProgram =
        TheEndOfAProgram::StoppedAtTheDeadline(THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS);
    let unanswered: TheEndOfAProgram = TheEndOfAProgram::StillRunningAfterTheStop {
        at_the_deadline_after: THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS
            + THE_BOUND_ON_ENDING_A_PROGRAM,
        stopped_for: THE_BOUND_ON_ENDING_A_PROGRAM,
    };
    // What:
    // the figure the sentence opens with,
    // one decimal place of how long the command waited before the deadline ended the wait,
    // which is the deadline and then the stop's own bound,
    // worked out from the same two constants the sentence prints.
    // Why:
    // A literal "0.6 s" here moved apart from the constants the moment the bound changed,
    // and the sentence is the behaviour this control holds.
    // In TS you'd write (pseudocode):
    // ```ts
    // const theWaitTheSentenceNames = ((THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS + THE_BOUND_ON_ENDING_A_PROGRAM) / 1000).toFixed(1) + ' s';
    // ```
    let the_wait_the_sentence_names: String = format!(
        "{:.1} s",
        (THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS + THE_BOUND_ON_ENDING_A_PROGRAM).as_secs_f64()
    );
    let quiet: String =
        super::super::install_support::the_deadline_failure(&request, &answered).text();
    let loud: String =
        super::super::install_support::the_deadline_failure(&request, &unanswered).text();
    assert!(
        !quiet.contains("still there"),
        "a stop the system answered says nothing about a program still running: {quiet}"
    );
    assert!(
        loud.contains("still there") && loud.contains("acts on no signal"),
        "a stop nothing acted on says the program may still be running and why: {loud}"
    );
    assert!(
        loud.contains(&the_wait_the_sentence_names),
        "the sentence gives the wait this command really made, not only the bound: {loud}"
    );
    // What:
    // how the sentence names where its measurement was taken,
    // which is a machine and a date rather than "this machine".
    // Why:
    // A reader on a slower machine read "a measurement on this machine" as a fact about their own.
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(quiet).toContain('on one machine, on 2026-12-22');
    // expect(quiet).not.toContain('a measurement on this machine');
    // ```
    assert!(
        quiet.contains("on one machine, on 2026-12-22"),
        "the sentence says whose machine the measurement was taken on: {quiet}"
    );
    assert!(
        !quiet.contains("a measurement on this machine"),
        "the sentence does not claim the measurement was taken on the reader's machine: {quiet}"
    );
}

/// What:
/// The example sentence the README prints for an ended question is the one this code really prints.
/// Why:
/// The README's block is the sentence a person meets when a `rustup` question does not answer,
/// and it was left holding the words "a measurement on this machine" for every machine (L-5).
/// A copy that no control compares drifts the moment the code's words change,
/// so this reads the README and asks it for the sentence built here.
#[test]
fn the_readme_quotes_the_sentence_the_deadline_really_prints() {
    // What:
    // the question the README's example ran,
    // and the state it describes: the deadline passed and the stop was answered.
    // Why:
    // The sentence differs by which question was asked and by whether the stop was answered,
    // so a control has to state both.
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = new RunRequest('rustup', ['which', '--toolchain', 'nightly-2026-12-22', 'rustc'], { deadline: THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS });
    // const end = { kind: 'stopped-at-the-deadline', waited: 500 };
    // ```
    let request: RunRequest = RunRequest::new(
        "rustup",
        &["which", "--toolchain", "nightly-2026-12-22", "rustc"],
    )
    .with_deadline(THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS);
    let end: TheEndOfAProgram =
        TheEndOfAProgram::StoppedAtTheDeadline(THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS);
    let message: String =
        super::super::install_support::the_deadline_failure(&request, &end).text();
    // What:
    // the README's own text,
    // compiled into the test binary so the control reads the file this crate ships.
    // Why:
    // A doc-drift control has to read the shipped document and not a copy of it.
    // In TS you'd write (pseudocode):
    // ```ts
    // const readme = readFileSync(new URL('../../README.md', import.meta.url), 'utf8');
    // ```
    let readme: &str = include_str!("../../../README.md");
    assert!(
        readme.contains(&message),
        "the README must quote this sentence word for word: {message}"
    );
    assert!(
        !readme.contains("a measurement on this machine"),
        "the README must not claim the measurement describes the reader's machine"
    );
}
