//! Controls for signalling one member of a tree through a descriptor:
//! the signal reaches the process that was found,
//! and a member the kernel refuses a descriptor for is left alone.

use super::*;
/// What:
///  `wait_within` collects a child this control owns,
///  ending it at the ceiling it is given
///  (siblings a reader might expect:
///  `Child::wait`,
///  which waits for ever;
///  `finished_within`,
///  which bounds work on a thread rather than a child).
/// Why:
///  Every site of this file reaps a child right after the control killed it,
///  so the reap is the crate's bounded one and not a wait with no end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitWithin } from '../process/child-waited-for-within-a-ceiling.ts'
/// ```
use crate::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
/// What:
///  `STOP_GRACE` is the crate's own bound on how long a stop waits after the kill for a member the kernel holds
///  (siblings:
///  `CHILD_TEST_DEADLINE`,
///  which bounds a child that is expected to work;
///  `STILL_RUNNING_BOUND`,
///  this file's window for reading that a signal was not taken).
/// Why:
///  The reaps here follow the control's own `kill`,
///  which is the one state that constant's doc sizes,
///  so no new number is typed beside them.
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
use std::time::{
    Duration,
    Instant,
};

/// How long a control waits before it calls a process it did not signal alive:
///  longer than a `SIGKILL` on its way takes.
const STILL_RUNNING_BOUND: Duration = Duration::from_millis(500);

/// A child of this test process that is nobody's step.
fn a_sleeper() -> Child {
    return monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(
        Command::new("sleep").arg("600").stdin(Stdio::null()),
    )
    .expect("a long-running child");
}

/// The member a look would have read for `child`.
#[cfg(target_os = "linux")]
fn member_of_the_sleeper(child: &Child) -> TreeMember {
    let pid: i32 = i32::try_from(child.id()).expect("a process number");
    let (started, _zombie): (u64, bool) =
        crate::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::identity_of(pid).expect("the sleeper is read");
    return TreeMember {
        pid,
        started,
    };
}

/// Whether `child` ended within the bound,
/// and how.
fn ended_within(
    child: &mut Child,
    bound: Duration,
) -> Option<i32> {
    use std::os::unix::process::ExitStatusExt;
    let deadline: Instant = Instant::now() + bound;
    loop {
        if let Some(status) = child.try_wait().expect("status") {
            return Some(status.signal().unwrap_or(0));
        }
        if Instant::now() >= deadline {
            return None;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// What:
///  A member the kernel refuses a descriptor for is not signalled at all.
/// Why:
///   A signal by number after a successful check is still a signal to a number:
/// the process the check proved can end and its number pass to another command before the call,
/// so a stop must never send one it cannot pin (P1 of the 2026-11-09 second review).
/// A descriptor limit is normal here (`NHR`),
/// so this is a path a stop really takes.
#[cfg(target_os = "linux")]
#[test]
fn a_member_the_kernel_refuses_a_descriptor_for_is_not_signalled() {
    let mut sleeper: Child = a_sleeper();
    let member: TreeMember = member_of_the_sleeper(&sleeper);
    refuse_the_next_descriptors(1);
    let delivered: Vec<Delivered> = kill_members(std::slice::from_ref(&member));
    let ended: Option<i32> = ended_within(&mut sleeper, STILL_RUNNING_BOUND);
    if ended.is_none() {
        sleeper.kill().expect("cleanup");
        // What: `wait_within(sleeper, STOP_GRACE)` collects the child this control killed, giving the kernel the stop's
        //  grace and no more.
        // Why:  a child the kernel will not release must not hold the module; the answer is let go because these lines are
        //  the control's cleanup.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reaped = waitWithin(sleeper, STOP_GRACE);
        // ```
        let _reaped = wait_within(sleeper, STOP_GRACE);
    }
    assert_eq!(
        delivered,
        vec![Delivered::Unproven],
        "a stop without a descriptor answers that it proved nothing, and nothing was sent"
    );
    assert!(
        ended.is_none(),
        "the member was signalled by its number after the kernel refused a descriptor for it: {ended:?}"
    );
}

/// The positive control:
/// with a descriptor to be had,
/// the same member is signalled and ends,
/// so the control above cannot pass by signalling nothing at all.
#[cfg(target_os = "linux")]
#[test]
fn a_member_with_a_descriptor_is_signalled() {
    let mut sleeper: Child = a_sleeper();
    let member: TreeMember = member_of_the_sleeper(&sleeper);
    let delivered: Vec<Delivered> = kill_members(std::slice::from_ref(&member));
    // The signalled member has to end, so this wait gives up only at the hang limit.
    let ended: Option<i32> = ended_within(
        &mut sleeper,
        monochromatic_waiting_in_tests::A_HANG,
    );
    if ended.is_none() {
        sleeper.kill().expect("cleanup");
        // What: `wait_within` collects the killed sleeper under `STOP_GRACE`.
        // Why:  the same cleanup as the control above, and the answer is let go.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reaped = waitWithin(sleeper, STOP_GRACE);
        // ```
        let _reaped = wait_within(sleeper, STOP_GRACE);
    }
    assert_eq!(
        delivered,
        vec![Delivered::Sent],
        "a member whose number was proven is signalled through its descriptor"
    );
    assert!(ended.is_some(), "the signalled member ended");
}

/// What:
///  Only "no such process" proves the process is gone;
/// any other refusal proves nothing.
/// Why:
///   Finding 3 of the third review:
/// a sandbox can permit `pidfd_open` and deny `pidfd_send_signal`,
/// and a refusal there says nothing about whether the step is still running.
/// Reading it as gone takes the ceiling away from a step that is still there.
///  The refusal cannot be produced on demand,
/// so the kernel's answer is injected.
#[cfg(target_os = "linux")]
#[test]
fn only_no_such_process_means_the_member_is_gone() {
    let mut sleeper: Child = a_sleeper();
    let member: TreeMember = member_of_the_sleeper(&sleeper);
    refuse_the_next_signal_with(libc::EPERM);
    let refused: Vec<Delivered> = kill_members(std::slice::from_ref(&member));
    let survivor: Option<i32> = ended_within(&mut sleeper, STILL_RUNNING_BOUND);
    if survivor.is_none() {
        sleeper.kill().expect("cleanup");
        // What: `wait_within` collects the killed sleeper under `STOP_GRACE`.
        // Why:  cleanup of the child that was left alone, with the crate's stop grace rather than no end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reaped = waitWithin(sleeper, STOP_GRACE);
        // ```
        let _reaped = wait_within(sleeper, STOP_GRACE);
    }
    // The positive control: the same member, refused with `ESRCH`, is gone because the kernel said so.
    let mut other: Child = a_sleeper();
    let other_member: TreeMember = member_of_the_sleeper(&other);
    other.kill().expect("cleanup");
    // What: `wait_within` collects the second sleeper this control killed, under `STOP_GRACE`.
    // Why:  the positive control's own cleanup must end the child and not wait on it for ever.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reaped = waitWithin(other, STOP_GRACE);
    // ```
    let _reaped = wait_within(other, STOP_GRACE);
    refuse_the_next_signal_with(libc::ESRCH);
    let absent: Vec<Delivered> = kill_members(std::slice::from_ref(&other_member));
    assert_eq!(
        refused,
        vec![Delivered::Unproven],
        "a refusal that is not `ESRCH` proves nothing about the member"
    );
    assert!(
        survivor.is_none(),
        "the member was reported gone and left alone although the refusal was not `ESRCH`: {survivor:?}"
    );
    assert_eq!(
        absent,
        vec![Delivered::Gone],
        "`ESRCH` is the one refusal that proves the process is gone"
    );
}
