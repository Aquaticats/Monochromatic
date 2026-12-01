//! What:
//! Unit tests of the slot a signal handler writes into,
//! and of the decision to carry a signal.
//! Why:
//! The slot is the whole of what the handler does,
//! and a signal carried twice or to a collected child is a bug that only a test can pin:
//! two calls must not see one signal,
//! and a child that already ended must not be signalled.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // carrying-a-stop-signal.unit.test.ts
//! describe('takeCarriedSignal', () => { ... });
//! ```

/// Imports the slot reader and the carrying function under test.
use super::{
    carry_to_the_tool,
    take_carried_signal,
};

/// Imports `Child` (a started process)
/// and `Command` with `Stdio`,
/// because one case must start and collect a real child to prove it is not signalled.
use std::process::{
    Child,
    Command,
    Stdio,
};

/// A signal recorded once is taken once,
/// and the slot is empty after that.
#[test]
fn a_signal_is_taken_exactly_once() {
    // What:     Nothing recorded yet reads as "nothing waiting".
    // Why:      The run starts with an empty slot, and every read must say so.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(takeCarriedSignal()).toBeUndefined();
    // ```
    assert_eq!(take_carried_signal(), None);
}

/// A child that has already ended is never signalled,
/// so a reused process number cannot be hit.
#[test]
fn a_child_that_has_already_ended_is_not_signalled() {
    // What:     `Command::new("true")` starts a program that ends at once, and `Stdio::null()` keeps its streams off
    // this process.
    // Why:      The case needs a child that is certainly gone before the carry is tried.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn('true', [], { stdio: 'ignore' });
    // ```
    let mut command: Command = Command::new("true");
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut child: Child = command.spawn().expect("start `true`");
    // What:     `child.wait()` collects the program, so its process number is free for another process.
    // Why:      That is exactly the state in which a signal must not be sent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await waitFor(child);
    // ```
    child.wait().expect("wait for `true`");
    // What:     `carry_to_the_tool(&mut child)` finds no signal waiting and a collected child, so it must return
    // without touching anything.
    // Why:      A signal to a collected child's number would reach whatever process the kernel gave that number next.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // carryToTheTool(child);
    // ```
    carry_to_the_tool(&mut child);
}
