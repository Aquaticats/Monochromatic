//! What:
//! The clock the sweep reads every age of an empty scope on:
//! how far this machine's `CLOCK_MONOTONIC` clock has run,
//! and the boot-time reading that stands beside it as the clock the sweep must not read an age on.
//! Why:
//! Split out of `control_group_sweep.rs`,
//! which judges the scope units an earlier run left,
//! to keep that file inside the code-line limit,
//! as `AGENTS.md` rule `MXL` says to split a file by role.
//! The reading of a clock is a role of its own:
//! neither item below judges a unit or asks a manager anything.
//! The two items are re-exported from `control_group_sweep`,
//! so their paths there are unchanged.

/// What:
/// `use std::time::Duration;` imports a span of time,
/// whose sibling `Instant` here would be one reading of a clock taken at a moment.
/// Why:
/// Both items below answer a span:
/// the clock's own reading since boot,
/// and the wrong clock's reading that the control compares it with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a number of milliseconds
/// ```
use std::time::Duration;

/// What:
/// `pub(crate) fn monotonic_now() -> Duration` is how far this machine's `CLOCK_MONOTONIC` clock has run.
/// Why:
/// The manager's `ActiveEnterTimestampMonotonic` is microseconds of that clock,
/// so the age of a unit is this reading minus that stamp,
/// and no clock that counts a suspend and no wall clock that can jump is part of it.
/// A reading that cannot be placed answers zero,
/// which makes no unit ever old enough:
/// the sweep then stops only the groups the kernel proves have run.
/// It is what the binary's own settings carry (`settings_of`),
/// so no file name and no fallback file is part of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function monotonicNow(): number
/// ```
pub(crate) fn monotonic_now() -> Duration {
    // What: `rustix::time::clock_gettime` is the kernel's `clock_gettime`, `ClockId::Monotonic` is `CLOCK_MONOTONIC`,
    //  and `Timespec` is the pair of whole seconds and nanoseconds it answers.
    // Why: the clock the manager stamps a unit on is this one, and the reading never fails for it.
    let read: rustix::time::Timespec =
        rustix::time::clock_gettime(rustix::time::ClockId::Monotonic);
    // What: `u64::try_from(read.tv_sec)` is the whole seconds as an unsigned count and `u32::try_from(read.tv_nsec)`
    //  the nanoseconds, each answering `None` where the value does not fit.
    // Why: a reading before boot is no age, and this step must never fail a run.
    let seconds: u64 = match u64::try_from(read.tv_sec) {
        Ok(found) => found,
        Err(_before_boot) => return Duration::ZERO,
    };
    let nanoseconds: u32 = match u32::try_from(read.tv_nsec) {
        Ok(found) => found,
        Err(_not_a_fraction_of_a_second) => return Duration::ZERO,
    };
    return Duration::new(seconds, nanoseconds);
}

/// What:
/// `fn boottime_from_uptime_text(text: &str) -> Option<Duration>` reads the first field of `/proc/uptime`,
/// which is `CLOCK_BOOTTIME` in seconds with two decimals.
/// Why:
/// It is kept beside the clock the ages are read on because it is the wrong one:
/// the control beside the sweep (`control_group_sweep_tests.rs`) uses it as the arm that must stop a unit,
/// which proves the injected suspend stands between the two clocks.
/// No production call reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function boottimeFromUptimeText(text: string): number | undefined
/// ```
#[cfg(test)]
pub(crate) fn boottime_from_uptime_text(text: &str) -> Option<Duration> {
    // What: `split(' ').next()?` is the first field, and `parse::<f64>().ok()?` reads it as a number.
    // Why: a file that holds something else is no answer at all.
    let seconds: f64 = text.split(' ').next()?.trim().parse::<f64>().ok()?;
    if !seconds.is_finite() || seconds < 0.0 {
        return None;
    }
    // What: `from_secs_f64(seconds)` is that number as a span.
    // Why: the timestamp it is subtracted from is a span too.
    return Some(Duration::from_secs_f64(seconds));
}
