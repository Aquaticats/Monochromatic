//! What:
//! The one reader of the sentence a refusal's message prints about the refusals it took before giving up:
//! how many the tool made,
//! how long passed from the first refusal,
//! and how much of that the pauses asked for.
//! Why:
//! A test that proves the tool really waited has to compare the wait the message states with the time the run took,
//! and reading the figure out of the message keeps the test from typing a second copy of a shipped budget.
//! The two figures are read apart because they are two facts:
//! only the pauses are what a budget holds,
//! and a pause promises at least the time it asks for.
//! The sentence is the one `being_written_cause_and_remedy` adds to its cause,
//! so a message that stops saying it fails here rather than passing on an empty wait.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/retry-lines/read-from-a-message.ts
//! export function triesAndWaitTheMessageSays(stderr: string): [number, number]
//! ```

/// Imports the span of time the wait is answered in.
use std::time::Duration;

/// What:
/// `fn tries_and_wait_the_message_says(stderr: &str) -> (u32, Duration, Duration)` answers the number of tries,
/// the wait the message states,
/// and the pauses it says that wait held,
/// and panics when the message states none of them.
/// Why:
/// A test that read no sentence would compare the run's time against nothing,
/// so a missing sentence has to be a failure here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function triesAndWaitTheMessageSays(stderr: string): [number, number] {
///   const after = stderr.split('was tried again ')[1];
///   if (after === undefined) throw new Error(`the message says nothing of the tries: ${stderr}`);
///   const [countText, rest] = after.split(' ', 2); // "5", "times over 15 ms of waiting ..."
///   ...
/// }
/// ```
pub fn tries_and_wait_the_message_says(stderr: &str) -> (u32, Duration, Duration) {
    // What:     `split_once` answers the text after the sentence's first words, and `.expect` panics with
    //           its message when the sentence is not there at all.
    // Why:      The count and the wait are the two figures the tool measured, and no test can supply them.
    let after: &str = stderr
        .split_once("was refused ")
        .expect("the message says how often the start was refused")
        .1;
    // What:     The count is the text up to the first space, and `rest` is what follows it.
    // Why:      The sentence's shape is `<count> times over <wait> ms of waiting`, so each figure sits at a
    //           fixed place.
    let (count_text, rest): (&str, &str) = after
        .split_once(' ')
        .expect("the count ends at a space");
    // What:     `count` parses that text as a whole number, and `.expect` panics when it is nothing of the kind.
    // Why:      A count read as zero would let a test pass on a message about no tries.
    let count: u32 = count_text
        .parse()
        .expect("the count of tries is a whole number");
    // What:     `wait_text` is the millisecond figure after `over`, up to ` ms`.
    // Why:      The wait is what the test compares a real elapsed time against.
    let wait_text: &str = rest
        .split_once("over ")
        .expect("the wait follows `over`")
        .1
        .split_once(" ms")
        .expect("the wait is in milliseconds")
        .0;
    // What:     The wait as a number of milliseconds.
    // Why:      `Duration::from_millis` needs a whole number, which is what the message prints.
    let milliseconds: u64 = wait_text
        .parse()
        .expect("the wait is a whole number of milliseconds");
    // What:     `asked_text` is the millisecond figure after `of which `, up to ` ms`.
    // Why:      The pauses are the figure a budget holds, and a test of the budget needs it apart from the wait.
    let asked_text: &str = rest
        .split_once("of which ")
        .expect("the pauses follow `of which`")
        .1
        .split_once(" ms")
        .expect("the pauses are in milliseconds")
        .0;
    // What:     The pauses as a number of milliseconds.
    // Why:      The same parse as the wait, because the message prints both the same way.
    let asked: u64 = asked_text
        .parse()
        .expect("the pauses are a whole number of milliseconds");
    return (
        count,
        Duration::from_millis(milliseconds),
        Duration::from_millis(asked),
    );
}
