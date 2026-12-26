//! Unit tests of the sound output thread's priority decision.

/// Import the decision rule and its outcome type from the parent module.
/// What:
///     `what_the_answer_leaves` is the pure rule that turns Windows' answer into the one log line
///     and whether the MMCSS task is held.
///     `PriorityOutcome` is that pair.
///     The sibling module item `SoundThreadTask` is not used here because it needs a live Windows thread.
/// Why:
///     A refusal must leave exactly one log line and keep the song playing,
/// which a pure rule shows without
///     a sound device or Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { whatTheAnswerLeaves, type PriorityOutcome } from "./sound_output_thread_priority";
/// ```
use super::{
    what_the_answer_leaves,
};

/// What:
///     `fn an_accepted_priority_holds_the_task_and_logs_nothing()` checks Windows' acceptance.
/// Why:
///     An accepted request needs no log line and keeps the task until the callback thread ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it("accepts the task without a log line", () => { ... });
/// ```
#[test]
fn an_accepted_priority_holds_the_task_and_logs_nothing() {
    // What:     `let outcome = what_the_answer_leaves(Ok(()));` asks the rule about an accepted request.
    // Why:      This is the answer path where MMCSS accepted the task.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = whatTheAnswerLeaves({ ok: true });
    // ```
    let outcome = what_the_answer_leaves(Ok(()));
    // What:     `assert_eq!(outcome.line, None);` expects no log line.
    // Why:      Only a refusal is worth a log line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(outcome.line).toBe(undefined);
    // ```
    assert_eq!(outcome.line, None);
    // What:     `assert!(outcome.held);` expects the task handle to be kept.
    // Why:      The callback thread must keep the MMCSS task until its end, when `Drop` reverts it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(outcome.held).toBe(true);
    // ```
    assert!(outcome.held);
}

/// What:
///     `fn a_refused_priority_leaves_one_line_and_the_song_playing()` checks Windows' refusal.
/// Why:
///     The player must log exactly one line naming the refusal and carry on at today's ordinary priority;
///     there is no error return that could stop playback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it("logs one line and keeps playing after a refusal", () => { ... });
/// ```
#[test]
fn a_refused_priority_leaves_one_line_and_the_song_playing() {
    // What:     `let outcome = what_the_answer_leaves(Err(0x8007_0005));` asks the rule about
    //           a Windows refusal with HRESULT 0x80070005 (access denied), the code Windows returns
    //           when the caller lacks the right to join the task.
    // Why:      The refusal path is the one that has to stay one log line and ordinary priority.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = whatTheAnswerLeaves({ ok: false, code: 0x80070005 });
    // ```
    let outcome = what_the_answer_leaves(Err(0x8007_0005));
    // What:     `let line = match outcome.line { Some(line) => line, None => panic!(...) };`
    //           extracts the owned `String` from `Some`, or fails the test on `None`.
    // Why:      A refusal must produce a line; `None` would mean the refusal is silent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = outcome.line ?? (() => { throw new Error("no line"); })();
    // ```
    let line = match outcome.line {
        Some(line) => line,
        None => panic!("a refused priority must leave one log line"),
    };
    // What:     `assert_eq!(line.lines().count(), 1);` counts the lines in the message.
    // Why:      The requirement is one line, not a multi-line block.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(line.split("\n").length).toBe(1);
    // ```
    assert_eq!(line.lines().count(), 1);
    // What:     `assert!(line.contains("0x80070005"));` looks for the error code in the line.
    // Why:      The person reading the log needs to know which refusal Windows gave.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(line).toContain("0x80070005");
    // ```
    assert!(line.contains("0x80070005"));
    // What:     `assert!(line.contains("normal priority"));` looks for the fallback sentence.
    // Why:      The line says the sound plays at the priority it had today.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(line).toContain("normal priority");
    // ```
    assert!(line.contains("normal priority"));
    // What:     `assert!(!outcome.held);` expects no MMCSS task to be held after a refusal.
    // Why:      A refused request leaves the thread at the ordinary priority it has today.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(outcome.held).toBe(false);
    // ```
    assert!(!outcome.held);
}
