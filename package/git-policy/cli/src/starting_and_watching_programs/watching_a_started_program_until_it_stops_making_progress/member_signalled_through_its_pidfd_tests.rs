//! Controls for signalling one member of a tree through a descriptor:
//! the signal reaches the process that was found,
//! and a member the kernel refuses a descriptor for is left alone.

use super::*;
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
    return crate::testing::test_process_owner::spawn_owned(
        Command::new("sleep").arg("600").stdin(Stdio::null()),
    )
    .expect("a long-running child");
}

/// The member a look would have read for `child`.
#[cfg(target_os = "linux")]
fn member_of_the_sleeper(child: &Child) -> TreeMember {
    let pid: i32 = i32::try_from(child.id()).expect("a process number");
    let (started, _zombie): (u64, bool) =
        crate::starting_and_watching_programs::which_programs_are_running_and_since_when::a_process_and_the_programs_below_it::identity_of(pid).expect("the sleeper is read");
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
        sleeper.wait().expect("reaped");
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
    let ended: Option<i32> = ended_within(&mut sleeper, STILL_RUNNING_BOUND);
    if ended.is_none() {
        sleeper.kill().expect("cleanup");
        sleeper.wait().expect("reaped");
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
/// and a refusal there says nothing about whether the step
/// is still running.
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
        sleeper.wait().expect("reaped");
    }
    // The positive control: the same member, refused with `ESRCH`, is gone because the kernel said so.
    let mut other: Child = a_sleeper();
    let other_member: TreeMember = member_of_the_sleeper(&other);
    other.kill().expect("cleanup");
    other.wait().expect("reaped");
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
