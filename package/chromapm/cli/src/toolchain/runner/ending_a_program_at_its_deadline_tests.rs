//! What:
//! Unit tests of the bounded wait after a stop:
//! a program the system never reports gone is answered as still there,
//! with no status and no stream,
//! and the figures the sentence gives come from the clock the caller passed.
//! Why:
//! The state under test needs a program the kernel holds,
//! which no stand-in on this machine produces without a stalled disk;
//! a clock the control moves and a child the control cleans up stand in for it,
//! so the state is reachable without signalling a program the control then leaves running.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // ending-a-program-at-its-deadline-tests.ts
//! test('a program the stop does not end is reported after the bound and never waited for', () => { ... });
//! ```

/// Imports the extension that reads the signal out of a wait's status word,
/// which is how the control checks the status a stop that was not answered carries.
use std::os::unix::process::ExitStatusExt;
/// Imports `Duration` from `std::time`,
/// the length of the bound the control's clock jumps by.
use std::time::Duration;

/// Imports the ending this control asks for directly,
/// which the file that declares it holds.
use super::ending_a_program_at_its_deadline::end_the_program_at_its_deadline;
/// Imports what this control uses from `super::the_stand_ins_the_controls_of_a_wait_share_tests`:
/// the shell it starts and the clock it moves.
use super::the_stand_ins_the_controls_of_a_wait_share_tests::{
    a_clock_that_jumps_by,
    start_a_shell,
};
/// Imports what this control uses from `super`:
/// the state it expects and the bound the clock jumps by.
use super::{
    THE_BOUND_ON_ENDING_A_PROGRAM,
    TheEndOfAProgram,
};

/// What:
/// A program the kernel is holding when the stop is sent is reported as stopped and still there,
/// after the bound and not before it.
/// Why:
/// This is M-2's state:
/// `SIGKILL` to a program in an uninterruptible wait is pending until the call returns,
/// so the old `wait()` waited for as long as the kernel took and printed nothing.
/// The state is stated by the clock,
/// not by the program:
/// the wait reads the bound before it asks the system about the program,
/// so a clock that has already spent the bound makes the answer `StillRunningAfterTheStop` whatever the kernel has done with the program meanwhile.
/// That is what the earlier control lacked (L-11 of the second pass of `0.2.7-alpha.31`):
/// it relied on the first ask still answering "not yet",
/// which a descheduled test thread,
/// or a kernel that reaped the program before the ask,
/// turns into a failure on a correct build.
#[test]
fn a_program_the_stop_does_not_end_is_reported_after_the_bound_and_never_waited_for() {
    // What:
    // a real program behind the child handle, so the call has something to ask about,
    // and a clock that reports the bound spent on its first reading after the stop.
    // Why:
    // The state under test is "the system does not report this program gone inside the bound",
    // which no stand-in on this machine produces without a stalled disk;
    // the clock is the control's, so the state is reached without the program's help at all.
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn('sh', ['-c', 'exec sleep 300']);
    // const clock = aClockThatJumpsBy(jump);
    // ```
    let mut child: std::process::Child = start_a_shell("exec sleep 300");
    let jumps_by: Duration = THE_BOUND_ON_ENDING_A_PROGRAM;
    let clock = a_clock_that_jumps_by(jumps_by);
    // What:
    // the answer of the function that ends a program at its deadline,
    // asked for directly so the program it is given is never really stopped.
    // Why:
    // A control must not signal a program it then leaves running,
    // and the state below is the one this function reports when the system never answers.
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = endTheProgramAtItsDeadline(child, started, clock);
    // ```
    let started: std::time::Instant = std::time::Instant::now();
    let answer =
        end_the_program_at_its_deadline(&mut child, started, &clock).expect("the wait answers");
    let _ = child.kill();
    let _ = child.wait();
    // What:
    // whether the answer is the state about a program that is still there,
    // which is the whole of what the bound buys.
    // Why:
    // The old code had no such state: it waited until the kernel let the program go.
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(answer.end.kind).toBe('still-running-after-the-stop');
    // ```
    assert!(
        answer.end.still_running_after_the_stop(),
        "a program the system never reports gone is answered as still there: {:?}",
        answer.end
    );
    // What:
    // the figures the failure sentence gives,
    // the whole wait and the length of the stop.
    // Why:
    // Both are read from the clock the caller passed, so a person's sentence and a control's reading come from one place.
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(answer.end.waited()).toBeDefined(); expect(answer.end.stoppedFor).toBeGreaterThanOrEqual(jumpsBy);
    // ```
    assert!(
        answer
            .end
            .waited()
            .is_some_and(|waited| return waited >= jumps_by),
        "the wait the answer names is at least one movement of the clock: {:?}",
        answer.end.waited()
    );
    let stopped_for: Duration = match answer.end {
        TheEndOfAProgram::StillRunningAfterTheStop {
            stopped_for,
            ..
        } => stopped_for,
        _ => panic!("the state was just checked: {:?}", answer.end),
    };
    assert!(
        stopped_for >= jumps_by,
        "the stop is reported as having lasted the bound it ran out: {stopped_for:?}"
    );
    assert_eq!(
        answer.output.stdout,
        Vec::<u8>::new(),
        "an ended question carries no stream"
    );
    assert!(
        answer.output.status.code().is_none(),
        "the status carried is the signal this command sent, which has no exit code"
    );
    assert_eq!(
        answer.output.status.signal(),
        Some(9),
        "the status carried names the stop this command sent"
    );
}
