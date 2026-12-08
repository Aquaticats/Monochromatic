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

use crate::process::child_awaited_through_a_pidfd::OwnedChild;
use crate::process::member_signalled_through_its_pidfd::{
    Delivered,
    kill_members,
    terminate_members,
};
use crate::process::process_tree::{
    TreeMember,
    descendants_of,
    member_of,
    still_running,
};
use crate::process::stop_waits_while_a_member_cannot_be_interrupted::escalation_waits;
use crate::process::stuck_children_reaped_when_the_kernel_lets_go::reap_soon;
use crate::push::child_watch_clock_marks_and_stopping::AfterTheStop;
use crate::push::child_watch_clock_marks_and_stopping::STOP_GRACE;
use crate::push::child_watch_clock_marks_and_stopping::STOP_POLL;
use crate::push::child_watch_clock_marks_and_stopping::after_the_stop_of;
use crate::push::child_watch_clock_marks_and_stopping::the_wait_after_the_kill;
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
pub(crate) async fn stop_owned_child(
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
    // What: The polite request reaches the child and every process below it, each through a descriptor opened while its
    //       number still named it, so no signal reaches a process that took a number afterwards.
    // Why:  Git removes its lock files and ends its helpers only when it is asked with a signal it catches.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const asked: Delivered[] = terminateMembers(tree);
    // ```
    let _asked: Vec<Delivered> = terminate_members(tree.as_slice());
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
    // What: The grace after the kill, during which the tree is waited for: the child and every process below it, each
    //       still the process that was read, until one of them ends or the bound comes.
    // Why:  A stopped child's helper can outlive the kill for a moment, and a value a caller hands is told that the
    //       child and the processes below it are gone, so it must not run while one of them still writes.
    //       The program's own stop waits the same way after its kill (`wait_for_tree`), and this wait is the library's
    //       own copy of that bound: the grace, extended only while a member is in uninterruptible sleep and up to the
    //       ceiling every stop is bounded by, counted from the kill.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const killed = now(); while (theWaitAfterTheKill(killed.elapsed(), tree)) await sleep(STOP_POLL);
    // ```
    let killed: Instant = Instant::now();
    while the_wait_after_the_kill(killed.elapsed(), tree.as_slice()) {
        tokio::time::sleep(STOP_POLL).await;
    }
    // A child the kernel did not release in the grace is handed to the reaper, which collects it when the kernel lets it go.
    if let Some(left) = owned.into_std_when_unreaped() {
        reap_soon(left);
    }
    after_the_stop_of(number, after_the_stop).await;
}

/// A platform without signals cannot end the child from this stop;
/// the child is left as it was.
// UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
#[cfg(not(unix))]
pub(crate) async fn stop_owned_child(
    _owned: OwnedChild,
    after_the_stop: Option<Arc<dyn AfterTheStop>>,
) {
    after_the_stop_of(0, after_the_stop).await;
}
