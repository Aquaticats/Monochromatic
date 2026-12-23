//! What:
//!  Admission and charging of one event-driven sweep while its run claim is held.
//! Why:
//!  A request lacking a current answer runs even when the account is spent.
//!  A cost record that cannot be read loses its power to hold any work.
//!  The boot and service readiness paths do not enter this device.
//!  See V5,
//!  V7 and V13 in `doc/planning/cli-git-zfs-lost-last-event-triggers-design.md`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const start = budget.admit(folder);
//! if (start.held) return start.reason;
//! const result = enumerate();
//! budget.finish(start, folder);
//! ```

use super::pass_budget_file::{
    NAME,
    read_window,
    save_window,
};
use super::pass_budget_record::{
    Window,
    charge,
};
use super::pass_mark::{
    MarkReading,
    the_waiting_request_mark_is_there,
    write_the_mark,
};
use super::sweeps_folder::SweepsFolder;
use std::time::Duration;

/// What:
///  The amount of completed pass time that holds an idle event.
/// Why:
///  Keep the allowance separate from the period and the retry schedule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PassLimit = { allowance: Duration, period: Duration };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct PassLimit {
    /// The threshold at which idle work is held.
    pub(crate) allowance: Duration,
    /// Elapsed time from one window's first charge to its expiry.
    pub(crate) period: Duration,
}

/// The project chose one second per minute on 2026-12-13 after measuring completed passes.
/// See the 28-clone and 4,097-child runs in
/// `doc/wrapper-and-shadow-integration-after-the-encrypted-sweep-2026-12-11.md`.
/// A running pass finishes and an unanswered request can pass a spent window.
pub(crate) const ACTIVE_LIMIT: Option<PassLimit> = Some(PassLimit {
    allowance: Duration::from_secs(1),
    period: Duration::from_mins(1),
});

/// What:
///  Read the same boot clock in the handler and the report.
/// Why:
///  An adjustment of the wall clock cannot grant a new allowance or prolong a hold.
///  Suspend counts toward expiry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const now = elapsedSinceBootIncludingSuspend();
/// ```
pub(crate) fn boot_time() -> Result<Duration, String> {
    let mut now = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: the pointer is to one writable timespec for the duration of the call.
    let result = unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &raw mut now) };
    if result != 0 {
        return Err(format!(
            "the boot clock could not be read ({})",
            std::io::Error::last_os_error()
        ));
    }
    let seconds = match u64::try_from(now.tv_sec) {
        Ok(seconds) => seconds,
        Err(error) => return Err(format!("invalid boot clock seconds ({error})")),
    };
    let nanos = match u32::try_from(now.tv_nsec) {
        Ok(nanos) => nanos,
        Err(error) => return Err(format!("invalid boot clock nanoseconds ({error})")),
    };
    return Ok(Duration::new(seconds, nanos));
}

/// What:
///  A limit with the clock and the one question asked of this event.
/// Why:
///  Both reads must follow the run claim and be repeated for the extra pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PassBudget = { limit: PassLimit, unanswered(): boolean, now(): Duration };
/// ```
pub(crate) struct PassBudget<'a> {
    /// Limits chosen for the whole handler.
    pub(crate) limit: PassLimit,
    /// Whether the event's own clone has an unanswered request.
    pub(crate) unanswered: &'a dyn Fn() -> Result<bool, String>,
    /// The elapsed clock shared by the service and every handler.
    pub(crate) now: &'a dyn Fn() -> Result<Duration, String>,
}

/// What:
///  The decision before the mark is removed.
/// Why:
///  A hold must leave the mark standing.
///  A clock or record failure must still allow a pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Admission = { held: string } | { chargeFrom?: Duration };
/// ```
pub(super) enum Admission {
    /// No enumeration.
    Held(String),
    /// Work with no reliable charge.
    Uncharged,
    /// Work whose duration must be recorded when it ends.
    ChargeFrom(Duration),
}

impl PassBudget<'_> {
    /// What:
    ///  Ask whether this event's own clone has an unanswered request.
    /// Why:
    ///   Both admission and a trigger that steps aside read the same question,
    ///  so the one clone lookup is named once here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const pending = (this.unanswered)();
    /// ```
    pub(super) fn event_has_unanswered_request(&self) -> Result<bool, String> {
        return (self.unanswered)();
    }

    /// Ask about the event first.
    /// A missing answer skips even the admission read of the account.
    pub(super) fn admit(
        &self,
        folder: &SweepsFolder,
        lines: &mut Vec<String>,
    ) -> Admission {
        return match self.try_admission(folder) {
            Ok(decision) => decision,
            Err(reason) => {
                lines.push(format!(
                    "the pass budget was not applied ({reason}), so the sweep runs"
                ));
                Admission::Uncharged
            }
        };
    }

    /// Only an idle event with a proven spent account and a saved mark may be held.
    fn try_admission(
        &self,
        folder: &SweepsFolder,
    ) -> Result<Admission, String> {
        let pending: bool = self.event_has_unanswered_request()?;
        if pending {
            let now: Duration = (self.now)()?;
            return Ok(Admission::ChargeFrom(now));
        }
        // A trigger that stepped aside for an unanswered request left this mark,
        // so its pass runs like the event's own unanswered request does.
        match the_waiting_request_mark_is_there(folder) {
            MarkReading::Absent => {}
            MarkReading::Present => {
                let now: Duration = (self.now)()?;
                return Ok(Admission::ChargeFrom(now));
            }
            MarkReading::Unreadable {
                reason,
            } => return Err(reason),
        }
        let now: Duration = (self.now)()?;
        let Some(window) = read_window(folder, now)? else {
            return Ok(Admission::ChargeFrom(now));
        };
        if !window.open_at(now, self.limit.period) || window.spent < self.limit.allowance {
            return Ok(Admission::ChargeFrom(now));
        }
        write_the_mark(folder)?;
        let mark = folder.pass_mark_path();
        let metadata = match std::fs::symlink_metadata(&mark) {
            Ok(metadata) => metadata,
            Err(error) => {
                return Err(format!(
                    "the mark {} could not be inspected ({error})",
                    mark.display()
                ));
            }
        };
        if !metadata.is_file() {
            return Err(format!("the mark {} is not a regular file", mark.display()));
        }
        return Ok(Admission::Held(format!(
            "held: the pass budget is spent for this window ({} ms spent, {} ms allowed in {} s from {}). The mark {} asks the next trigger to sweep.",
            window.spent.as_millis(),
            self.limit.allowance.as_millis(),
            self.limit.period.as_secs(),
            window.stamp,
            mark.display()
        )));
    }

    /// Charge a completed attempt,
    /// including a refusal,
    /// before another taker can use the account.
    pub(super) fn finish(
        &self,
        folder: &SweepsFolder,
        started: Duration,
        lines: &mut Vec<String>,
    ) {
        if let Err(reason) = self.try_charge(folder, started) {
            lines.push(format!(
                "the sweep ran but its elapsed time could not be charged to {} ({reason})",
                folder.directory().join(NAME).display()
            ));
        }
    }

    /// A newly expired window gets the full charge even for a pass longer than the period.
    fn try_charge(
        &self,
        folder: &SweepsFolder,
        started: Duration,
    ) -> Result<(), String> {
        let ended = (self.now)()?;
        let elapsed = match ended.checked_sub(started) {
            Some(elapsed) => elapsed,
            None => {
                return Err(String::from(
                    "the boot clock moved backwards during the pass",
                ));
            }
        };
        let previous: Option<Window> = read_window(folder, ended)?;
        let next = charge(previous, ended, elapsed, self.limit.period);
        return match save_window(folder, &next) {
            Ok(()) => Ok(()),
            Err(error) => Err(error.to_string()),
        };
    }
}

#[cfg(test)]
#[path = "pass_budget_tests.rs"]
mod tests;
