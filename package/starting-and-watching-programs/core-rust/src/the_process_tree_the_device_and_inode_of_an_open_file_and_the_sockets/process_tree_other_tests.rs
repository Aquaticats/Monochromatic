//! Controls for the process-tree branches of platforms without `/proc`,
//! which the Linux build does not compile.

use super::*;
/// What:
///  `wait_within` collects a child this control owns,
///  ending it at the ceiling it is given
///  (siblings a reader might expect:
///  `Child::wait`,
///  which waits for ever;
///  `try_wait`,
///  which only looks).
/// Why:
///  The sleeper here is killed by the control and then reaped,
///  so the reap takes a bound of the crate's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitWithin } from './child-waited-for-within-a-ceiling.ts'
/// ```
use crate::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
/// What:
///  `STOP_GRACE` is the crate's own bound on how long a stop waits after the kill for a member the kernel holds
///  (sibling a reader might expect:
///  `CHILD_TEST_DEADLINE`,
///  which bounds a child that is expected to work).
/// Why:
///  This reap follows the control's own `kill`,
///  which is the one state that constant's doc sizes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { STOP_GRACE } from '../push/child-watch-clock-marks-and-stopping.ts'
/// ```
use crate::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::STOP_GRACE;
use std::process::{
    Child,
    Command,
    Stdio,
};

/// A live child of this process is not reported:
/// only Linux lists processes,
/// so the tree is empty elsewhere.
#[test]
fn no_descendant_is_found_without_proc() {
    let mut sleeper: Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(
        Command::new("sleep").arg("30").stdin(Stdio::null()),
    )
    .expect("sleep starts");
    let own: i32 = i32::try_from(std::process::id()).expect("a process number");
    assert_eq!(descendants_of(own), Vec::<TreeMember>::new());
    sleeper.kill().expect("sleep is killed");
    // What: `wait_within(sleeper, STOP_GRACE)` collects the killed sleeper under the crate's stop grace.
    // Why:  a sleeper the kernel will not release must not hold the module; the answer is let go because these lines are
    //  the control's cleanup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reaped = waitWithin(sleeper, STOP_GRACE);
    // ```
    let _reaped = wait_within(sleeper, STOP_GRACE);
}

/// A process that exists is still not "still running":
/// nothing was found,
/// so nothing counts as found.
#[test]
fn a_live_process_is_not_still_running_without_proc() {
    let own: TreeMember = TreeMember {
        pid: i32::try_from(std::process::id()).expect("a process number"),
        started: 1,
    };
    assert!(!still_running(&own));
}
