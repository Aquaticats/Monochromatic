//! What:
//!  How much of a command's bound is left counted from the command's own start,
//!  who ended a command whose exit was read first,
//!  and the wait that learns a child exited without reaping it.
//! Why:
//!  The bound counts from the kernel's record of the command's start,
//!  the same clock decides whether the line's own timeout ended the command,
//!  and the child stays unreaped until that decision is made,
//!  so these three live in a file of their own beside the wait,
//!  which keeps the wait inside the repository's per-file line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const left = remainingOf(started, bound); // how much of the bound is still left
//! const ending = endingOfAnExitReadFirst(line, started, status);
//! ```

use crate::supervisor_proc::tick;
use crate::support_observation_bound_what_the_wait_answers_with::{
    Ending,
    LineBound,
};
use std::os::unix::process::ExitStatusExt as _;

/// What:
///  How much of `bound` is left,
///  counted from the command's own start.
/// Why:
///  A control's bound is a bound on the command,
///  so it counts from the instant the command began,
///  which the kernel recorded when it created the process:
///  no work of this parent after the spawn,
///  and no delay of a loaded host in reaching the wait,
///  moves the deadline,
///  and a wait given a child another program started still counts the bound as its control stated it.
///  The start is recorded in whole clock ticks,
///  so the count is short by less than one tick and the command is never ended after its bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const left = birthTicks * tick + bound - bootNow(); // never longer than the bound
/// ```
pub(crate) fn remaining_of(
    started: u64,
    bound: std::time::Duration,
) -> std::time::Duration {
    let period_ns: u128 = tick().as_nanos();
    let birth_ns: u128 = u128::from(started).saturating_mul(period_ns);
    let deadline_ns: u128 = birth_ns.saturating_add(bound.as_nanos());
    let left_ns: u128 = deadline_ns.saturating_sub(boot_now_ns());
    return std::time::Duration::from_nanos(u64::try_from(left_ns).unwrap_or(u64::MAX));
}

/// The boot clock now,
///  in nanoseconds:
///  the clock a process's start is recorded in.
fn boot_now_ns() -> u128 {
    let mut now: libc::timespec = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: `clock_gettime` writes the one `timespec` it is given and reads no memory of ours.
    let asked: libc::c_int = unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &raw mut now) };
    assert_eq!(asked, 0, "the boot clock answers");
    let seconds: u128 = u128::try_from(now.tv_sec).expect("a boot time is not before the boot");
    let nanoseconds: u128 =
        u128::try_from(now.tv_nsec).expect("a part of a second is not negative");
    return seconds
        .saturating_mul(1_000_000_000)
        .saturating_add(nanoseconds);
}

/// What:
///  Who ended a command whose exit this wait read from its waiter,
///  which is the arm where its own deadline did not decide.
/// Why:
///  A command's ending is its own unless this wait can name what made it,
///  and one thing can:
///  a line of this harness's bounded form puts a `timeout` of the same bound in front of the program,
///  that `timeout` sends `SIGKILL` to the whole group it leads and dies with it when its own timer fires,
///  and `SIGKILL` cannot be ignored,
///  so the command this wait holds comes back as a death by `SIGKILL` with no code.
///  The exit can reach this wait before its deadline runs out,
///  because this wait's deadline and the line's timer keep one value,
///  the line's own bound is reached at the same moment,
///  and a wait that is read late still reads a message already in hand.
///  A command that kills itself with `SIGKILL` before its line's bound is its own,
///  and a line that is not this harness's bounded form carries no timer of the bound at all,
///  so both stay `Ending::Itself`.
///  The status alone cannot say which of the two sent the signal,
///  so a command's own `SIGKILL` that this wait reads at or after its line's bound is read as the bound's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (line.stated === undefined) return Ending.Itself; // no timer of the bound is in this line
/// if (status.signal !== SIGKILL) return Ending.Itself; // only the line's `timeout` dies by the signal it sends
/// if (remainingOf(started, line.stated) > 0) return Ending.Itself; // the line's bound was not reached yet
/// return Ending.AtTheBound;
/// ```
pub(crate) fn ending_of_an_exit_read_first(
    line: LineBound,
    started: u64,
    status: std::process::ExitStatus,
) -> Ending {
    // `undefined` here is `None`: a line that states no bound of its own carries no timer that could have ended it.
    let Some(line_bound) = line.stated else {
        return Ending::Itself;
    };
    // Only a death by `SIGKILL` can be the line's own `timeout`, which dies by the signal it sends to its group.
    if status.signal() != Some(libc::SIGKILL) {
        return Ending::Itself;
    }
    // The line's own bound has been reached by this wait's own clock,
    //  which counts from the command's start as the line's timer does (`remaining_of`).
    if !remaining_of(started, line_bound).is_zero() {
        return Ending::Itself;
    }
    // Only a `SIGKILL` at or after the bound the line states is the bound's doing.
    return Ending::AtTheBound;
}

/// What:
///  Wait until the child exits,
///  without reaping it.
/// Why:
///  A reaped process frees its number,
///  and another process of the account can be given it at once;
///  `WNOWAIT` leaves the child a zombie,
///  so its number and its group's number still name it while this wait may still have to signal them.
pub(crate) fn wait_for_the_exit(pid: libc::pid_t) -> std::io::Result<()> {
    let mut ended: libc::siginfo_t = unsafe { std::mem::zeroed() };
    loop {
        // SAFETY: `waitid` writes the one `siginfo_t` it is given and reads no memory of ours;
        //  `WNOWAIT` says the child is not reaped.
        let answered: libc::c_int = unsafe {
            libc::waitid(
                libc::P_PID,
                libc::id_t::try_from(pid).expect("a pid fits the id type"),
                &raw mut ended,
                libc::WEXITED | libc::WNOWAIT,
            )
        };
        if answered == 0 {
            return Ok(());
        }
        let error: std::io::Error = std::io::Error::last_os_error();
        if error.kind() != std::io::ErrorKind::Interrupted {
            return Err(error);
        }
    }
}
