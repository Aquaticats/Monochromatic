//! What:
//!  The library's own stop of a child its caller owns:
//!  the whole tree the child started,
//! ended the way a watched wait ends one,
//!
//!  and what the caller asked to run once both are gone.
//! Why:
//!  A wait that owns a child is the one path that can end it without a number a reuse can reach,
//!  and it needs no lock ledger of its own:
//!  the child it stops is a step of the program's own,
//! and what that step leaves is the caller's to know.
//!  So the library ends the child from its own pieces and the caller's value says what to run once it is gone,
//!  which is what keeps a library's wait from naming the program's stop and the program's lock folder.
//!  It stands beside the value that owns the child (`child_awaited_through_a_pidfd`),
//! and not in `push/child_watch_clock_marks_and_stopping.rs` where it began:
//!  a stop that takes that value makes the watcher's file use the file of the value,
//!  and the file of the value already names the watcher's file for its grace,
//!  which is a loop between two files that `rust/file-order-in-folder` refuses
//!  (`layout-allow-list/file-rule.txt` records no such pair).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function stopOwnedChild(child: OwnedChild, afterTheStop?: AfterTheStop): Promise<void>
//! ```

use crate::starting_programs_catching_signals_and_keeping_their_output::child_awaited_through_a_pidfd::OwnedChild;
use crate::watching_a_started_program_until_it_stops_making_progress::member_signalled_through_its_pidfd::{
    Delivered,
    kill_members,
    terminate_members,
};
use crate::which_programs_are_running_and_since_when::a_process_and_the_programs_below_it::{
    TreeMember,
    descendants_of,
    member_of,
    still_running,
};
use crate::watching_a_started_program_until_it_stops_making_progress::stop_waits_while_a_member_cannot_be_interrupted::escalation_waits;
use crate::watching_a_started_program_until_it_stops_making_progress::stuck_children_reaped_when_the_kernel_lets_go::reap_soon;
use crate::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::AfterTheStop;
use crate::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::STOP_GRACE;
use crate::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::STOP_POLL;
use crate::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::after_the_stop_of;
use std::sync::Arc;
use std::time::Instant;

/// What:
///  Ends a child its caller owns,
///  and every process that child started,
///  the way a watched wait does when its bound comes:
///  a catchable request first,
///  a bounded grace,
///  then the kill,
///  and then what the caller asked to happen once both are gone.
///  The child is taken by value,
///  so the value that owns it cannot outlive the stop
///  and no other process can hold its number while it is signalled.
/// Why:
///  A wait that owns a child is the one path that can end it without a number a reuse can reach,
///  and it needs no lock ledger of its own:
///  the child it stops is a step of the program's own,
///  and what that step leaves is the caller's to know.
///  So the library ends the child from its own pieces and the caller's value says what to run once it is gone,
///  which is what keeps a library's wait from naming the program's stop and the program's lock folder.
///  The order and every bound are the ones the program's own stop of a push uses,
///  so a step ended here ends the same processes within the same grace.
/// Gotcha:
///  A child the kernel holds past the grace is handed to the reaper that waits for it,
///  never waited for here:
///  a kill cannot cut an uninterruptible call,
///  so waiting for that child would be waiting for the kernel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function stopOwnedChild(child: OwnedChild, afterTheStop?: AfterTheStop): Promise<void> {
///   const tree = [memberOf(child.id), ...descendantsOf(child.id)];
///   signalAll(tree, 'SIGTERM');
///   if (!(await raceAll([child.exited, ...treeEnded(tree)], STOP_GRACE))) child.kill('SIGKILL');
///   await raceAll([child.exited, delay(STOP_GRACE)]);
///   await waitForTree(tree, STOP_GRACE);
///   signalAll(descendants, 'SIGKILL');
///   afterTheStop?.();
/// }
/// ```
#[cfg(unix)]
pub async fn stop_owned_child(
    mut owned: OwnedChild,
    after_the_stop: Option<Arc<dyn AfterTheStop>>,
) {
    // What: The number this stop names in its lines, read once while the child it belongs to has not been reaped.
    // Why:  A value whose child was reaped answers zero, so a figure read afterwards would name no process at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const number = owned.id;
    // ```
    let number: u32 = owned.id();
    // The processes below the child are read before it is signalled, because a process's link to its parent is gone once the
    // parent has exited: a step's helpers (a transport, a hook) would otherwise outlive it and hold its output open.
    let below: Vec<TreeMember> = i32::try_from(number)
        .map(descendants_of)
        .unwrap_or_default();
    // The child itself, read as a member while its number is certainly its own: the value that owns it has not reaped it.
    let mut tree: Vec<TreeMember> = i32::try_from(number)
        .ok()
        .and_then(member_of)
        .into_iter()
        .collect();
    tree.extend(below.iter().cloned());
    // What: The polite request reaches the child itself by its number, as the program's own stop of a push sends it, and
    //       every process below it through a descriptor opened while its number still named it.
    // Why:  Git removes its lock files and ends its helpers only when it is asked with a signal it catches,
    //       and the child is this process's own unreaped one, so its number is certainly its own: no process can have
    //       taken it, and the signal needs no record read to prove it.
    //       A stop that asked only through a descriptor first would send nothing when the record of a child that has just
    //       ended or a record the system refuses answers nothing, and that child would then pay the whole grace and be
    //       killed, which is what this signal exists to spare it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // askTheChildToStop(number); terminateMembers(below);
    // ```
    ask_to_stop(number);
    let _asked: Vec<Delivered> = terminate_members(below.as_slice());
    let asked: Instant = Instant::now();
    let mut ended: bool = false;
    // What: The grace before the kill, during which the child's own end is awaited on its pidfd.
    // Why:  A step that is only slow ends here, and a step the kernel holds is the one this grace runs past, up to the
    //       ceiling every stop is bounded by.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (!ended && escalationWaits(now() - asked, STOP_GRACE, tree)) ended = await raceTimeout(child.exited, STOP_POLL);
    // ```
    while !ended && escalation_waits(asked.elapsed(), STOP_GRACE, tree.as_slice()) {
        ended = tokio::time::timeout(STOP_POLL, owned.wait()).await.is_ok();
    }
    if !ended {
        // The child is killed through the value that owns it and has not reaped it, so the signal reaches that child and
        // never a process that took its number.
        let _killed: std::io::Result<()> = owned.kill();
        // The grace after the kill: a child in an uninterruptible call cannot act on the signal until the kernel releases
        // it, so the wait is bounded here and the child is never waited for past that bound.
        let _ended_in_time = tokio::time::timeout(STOP_GRACE, owned.wait()).await;
    }
    // What the child started outlives it: its transport helper holds the connection and its hook may never exit.
    // They were asked to end, so they get what is left of the grace and are then killed.
    while escalation_waits(asked.elapsed(), STOP_GRACE, below.as_slice())
        && below.iter().any(still_running)
    {
        tokio::time::sleep(STOP_POLL).await;
    }
    let _killed_below: Vec<Delivered> = kill_members(below.as_slice());
    // What: The grace after the kill, and nothing longer: the tree, each member still the process that was read, is
    //       waited for until it is gone or the grace is over, counted from the kill.
    // Why:  A stopped child's helper can outlive the kill for a moment, and a value a caller hands is told that the
    //       child and the processes below it are gone, so it must not run while one of them still writes.
    //       The bound is the program's own after its kill: `wait_for_tree` waits this flat grace and no more
    //       (`push/stop_of_a_push_and_sweep_of_its_locks.rs`), and only the grace BEFORE the kill is extended for a
    //       member in uninterruptible sleep, up to the ceiling every stop is bounded by. A member the kernel still holds
    //       after the kill is left to the stale-lock judgement and to the release that the next look gives it, never
    //       waited for here past the grace.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const killed = now(); while (killed.elapsed() < STOP_GRACE && tree.some(stillRunning)) await sleep(STOP_POLL);
    // ```
    let killed: Instant = Instant::now();
    while killed.elapsed() < STOP_GRACE && tree.iter().any(still_running) {
        tokio::time::sleep(STOP_POLL).await;
    }
    // A child the kernel did not release in the grace is handed to the reaper, which collects it when the kernel lets it go.
    if let Some(left) = owned.into_std_when_unreaped() {
        reap_soon(left);
    }
    after_the_stop_of(number, after_the_stop).await;
}

/// What:
///  Asks the child to end with the signal it catches,
///  by its number and only while that number names a process at all.
/// Why:
///   The child is this process's own unreaped one,
///  so no process can have taken its number,
///  and the request needs no record read to prove it.
///  A child that was already reaped answers zero,
///  and a signal to number zero reaches every process of this command's group,
///  so no signal is sent then.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (number > 0) process.kill(number, 'SIGTERM');
/// ```
#[cfg(unix)]
fn ask_to_stop(number: u32) {
    let Ok(pid) = libc::pid_t::try_from(number) else {
        return;
    };
    if pid <= 0 {
        return;
    }
    // SAFETY: `kill` takes two integers and touches no memory; the number is this process's own unreaped child, so it
    // names that child and no other.
    unsafe { libc::kill(pid, libc::SIGTERM) };
}

/// A platform without signals asks the child nothing,
/// and the kill is all it has.
// UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
#[cfg(not(unix))]
fn ask_to_stop(_number: u32) {}

/// This stop's own controls stay out of the release executable.
#[cfg(any(
    any(test, feature = "test-only-switches"),
    feature = "test-only-switches"
))]
#[path = "child_awaited_through_a_pidfd_stopping_the_child_and_the_processes_it_started_tests.rs"]
mod tests;

/// A platform without signals cannot end the child from this stop;
/// the child is left as it was.
// UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
#[cfg(not(unix))]
pub async fn stop_owned_child(
    _owned: OwnedChild,
    after_the_stop: Option<Arc<dyn AfterTheStop>>,
) {
    after_the_stop_of(0, after_the_stop).await;
}
