//! What:
//!  The time a clone was made,
//!  and whether the change times of its entries can still be compared with it.
//! Why:
//!  An entry whose change time is older than the clone was not changed in it.
//!  That holds only while the clock the change times are written from has not been set back.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const made = readWhenNow();
//! const reason = whyChangeTimesCannotSay(made, readWhenNow());
//! ```

/// Import the boot's identity.
/// What:
///  `current_boot_id` answers the kernel's identity of the running boot,
///  empty when it cannot be read.
/// Why:
///  The clock that counts since boot starts again at a reboot,
///  so two readings compare only within one boot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { currentBootId } from 'starting-and-watching-programs';
/// ```
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::current_boot_id;

/// Nanoseconds in one second.
const NANOSECONDS_PER_SECOND: i128 = 1_000_000_000;

/// How far the clock of the change times may fall behind the clock that counts since boot
/// before the change times stop counting.
/// Why:
///  A change is at risk only when the clock was set back by more than the time between
///  the making of the clone and the change,
///  and nobody can change a clone before its mount.
///  The quickest mount in this computer's records of its adds took 159 ms (2026-12-24),
///  and the clock's ordinary correction moves it by less than a millisecond in that time.
const CLOCK_STEPPED_BACK_NANOSECONDS: i128 = 50_000_000;

/// What:
///  One reading of the clocks,
///  `i128` because nanoseconds since 1970 are wider than the signed 64 bits of a difference need.
/// Why:
///  It is written beside what a new clone counts as written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type When = { boot: string; realtime: bigint; sinceBoot: bigint };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct When {
    /// The boot the reading was made in.
    pub(crate) boot: String,
    /// Nanoseconds since 1970 on the clock the file system takes change times from.
    pub(crate) realtime: i128,
    /// Nanoseconds since boot,
    /// a clock nobody can set.
    pub(crate) since_boot: i128,
}

/// One of the kernel's clocks in nanoseconds.
fn read_a_clock(clock: libc::clockid_t) -> Option<i128> {
    let mut read: libc::timespec = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: the pointer is to a `timespec` of this call's own, which the kernel fills.
    let answer: libc::c_int = unsafe { libc::clock_gettime(clock, &raw mut read) };
    if answer != 0 {
        return None;
    }
    return Some(i128::from(read.tv_sec) * NANOSECONDS_PER_SECOND + i128::from(read.tv_nsec));
}

/// What:
///  The clocks now,
///  or nothing when the machine cannot say them or its boot.
/// Why:
///  The coarse clock is the one the file system's change times come from,
///  so a change made after this reading is never older than it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readWhenNow(): When | undefined
/// ```
pub(crate) fn read_when_now() -> Option<When> {
    let boot: &str = current_boot_id();
    if boot.is_empty() {
        return None;
    }
    return Some(When {
        boot: String::from(boot),
        realtime: read_a_clock(libc::CLOCK_REALTIME_COARSE)?,
        since_boot: read_a_clock(libc::CLOCK_BOOTTIME)?,
    });
}

/// What:
///  Why change times cannot be compared with `made`,
///  or nothing when they can.
/// Why:
///  A clock set back would give a new change an old time,
///  and a comparison of the trees is then made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whyChangeTimesCannotSay(made: When, now: When): string | undefined
/// ```
pub(crate) fn why_change_times_cannot_say(
    made: &When,
    now: &When,
) -> Option<&'static str> {
    if made.boot != now.boot {
        return Some("the computer was restarted since the copy was made");
    }
    let then: i128 = made.realtime - made.since_boot;
    let offset: i128 = now.realtime - now.since_boot;
    if offset < then - CLOCK_STEPPED_BACK_NANOSECONDS {
        return Some("the computer's clock was set back since the copy was made");
    }
    return None;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_proof_when_a_clone_was_made_tests.rs"]
mod tests;
