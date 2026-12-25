//! What:
//!  The parent's wait for the companion's child,
//!  which ends when the child ends and at no time of its own,
//!  and says on the way that it is still waiting.
//! Why:
//!  A child that is alive and late is waited for.
//!  On 2026-12-25 a host at a load average of 110 to 190,
//!  with programs waiting for the disk 80% of the time,
//!  made this child answer later than the 100 ms it was given,
//!  and the add left the ZFS clone for Git's own checkout,
//!  which was still copying after 45 minutes where a clone takes about one
//!  (issue 7309).
//!  A child that has ended is found at once all the same,
//!  because the kernel wakes the wait then:
//!  no time has to pass to learn it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const notice = setInterval(sayStillWaiting, repeat);
//! const ending = await child.ended; // no timeout
//! clearInterval(notice);
//! ```

use super::companion_process_calls::{
    Exit,
    pause,
    pid_descriptor,
    ready_within,
    reap_now,
};
use std::os::fd::OwnedFd;
use std::time::{
    Duration,
    Instant,
};

/// How long the parent pauses before it looks again where the kernel will not wake it:
/// no pid descriptor could be had,
/// or the `poll` on it was refused.
/// The same pause a refused `fork` of this check takes.
const LOOK_AGAIN_PAUSE: Duration = Duration::from_millis(50);

/// What:
///  Who hears that a wait goes on.
///  A `trait` is an interface.
/// Why:
///  The add prints a line,
///  while a control collects the calls or ends the child from inside one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface HearsThatTheWaitGoesOn { stillWaiting(pid: number, waited: number): void }
/// ```
pub trait HearsThatTheWaitGoesOn {
    /// Called with the child's process number and the time waited so far.
    fn still_waiting(
        &mut self,
        pid: libc::pid_t,
        waited: Duration,
    );
}

/// What:
///  When a wait that goes on says so,
///  and who hears it.
///  `&'a mut dyn Trait` is a borrowed value of some type that implements the interface,
///  which may change itself;
///  `'a` says it lives at least as long as this value does.
/// Why:
///  A control names times short enough to run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Waiting = { firstAfter: number; repeat: number; hears: HearsThatTheWaitGoesOn };
/// ```
pub struct Waiting<'a> {
    /// How long the wait is silent before its first line.
    pub first_after: Duration,
    /// How long between two lines after the first.
    pub repeat: Duration,
    /// Who is told each time a line is due.
    pub hears: &'a mut dyn HearsThatTheWaitGoesOn,
}

/// What:
///  Wait for one child until it ends,
///  and answer how it ended.
///  `Exit::StillRunning` comes back only when the kernel refuses to say anything about this child,
///  which leaves the verdict to the records it wrote.
/// Why:
///  The wait has no deadline,
///  so a late answer is still an answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function waitUntilTheChildEnds(pid: number, waiting: Waiting): Promise<Exit>
/// ```
pub(super) fn wait_until_the_child_ends(
    child: libc::pid_t,
    waiting: &mut Waiting<'_>,
) -> Exit {
    // What:     `.ok()` turns a `Result` (success or error) into an `Option` (value or nothing), dropping the error.
    //           The value is a "pid descriptor": a file handle the kernel marks readable when the process ends.
    // Why:      with it the wait sleeps until the child ends; without it the loop below looks again after a short pause.
    let descriptor: Option<OwnedFd> = pid_descriptor(child).ok();
    let began: Instant = Instant::now();
    let mut say_at: Duration = waiting.first_after;
    loop {
        // What:     `match` picks a branch by the shape of the answer: `Ok` holds an ending, `Err` a refused call.
        // Why:      an ending is the only thing that finishes the wait; time never does.
        match reap_now(child) {
            Ok(Exit::StillRunning) => {}
            Ok(ended) => return ended,
            Err(_no_such_child) => return Exit::StillRunning,
        }
        let waited: Duration = began.elapsed();
        if waited >= say_at {
            waiting.hears.still_waiting(child, waited);
            say_at = waited.saturating_add(waiting.repeat);
        }
        // The sleep lasts until the next line is due, or less where the child ends first.
        let until_the_line: Duration = say_at.saturating_sub(began.elapsed());
        // What:     `&descriptor` lends the handle without giving it away. `Some(..)` is "there is one", `None` "there is none".
        // Why:      a refused `poll` (an interrupting signal, no memory) pauses instead of spinning.
        match &descriptor {
            Some(handle) => {
                if ready_within(handle, until_the_line).is_err() {
                    pause(LOOK_AGAIN_PAUSE);
                }
            }
            None => pause(until_the_line.min(LOOK_AGAIN_PAUSE)),
        }
    }
}
