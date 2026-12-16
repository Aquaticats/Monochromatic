//! What:
//!  The one window of completed ZFS passes the run claim holder accounts for.
//! Why:
//!  The first charge starts a window.
//!  A pass that crosses its end must spend time in the new window,
//!  even if the whole window elapsed while the pass ran.
//!  The boot clock decides expiry across suspend and wall clock adjustments.
//!  The ISO timestamp is for a person reading the record.
//!  See V13 in `doc/planning/cli-git-zfs-lost-last-event-triggers-design.md`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const window = charge(current, ended, elapsed, period);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::{
    instant_of_iso,
    now_iso,
};
use std::time::Duration;

/// One complete replacement of this version is the whole account.
const VERSION: &str = "v1";

/// One clock reading has millisecond precision in the file.
const MILLISECOND: Duration = Duration::from_millis(1);

/// What:
///  The open window's first charge and cumulative elapsed pass time.
/// Why:
///  Callers need to report the same boundary that decides admission.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Window = { openedMs: bigint, spentMs: bigint, stamp: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Window {
    /// Time since boot at the end of the first pass in this window.
    pub(crate) opened: Duration,
    /// Elapsed time of all charged passes.
    pub(crate) spent: Duration,
    /// Wall clock at the first charge.
    pub(crate) stamp: String,
}

impl Window {
    /// Keep the writer's seconds exact to the same millisecond as its ISO stamp.
    pub(super) fn line(&self) -> String {
        return format!(
            "{VERSION} {}.{:03} {} {}\n",
            self.opened.as_secs(),
            self.opened.subsec_millis(),
            self.spent.as_millis(),
            self.stamp
        );
    }

    /// The boundary belongs to the next window.
    pub(crate) fn open_at(
        &self,
        now: Duration,
        period: Duration,
    ) -> bool {
        return now
            .checked_sub(self.opened)
            .is_some_and(|age| return age < period);
    }

    /// Require a whole line and an offset on the stamp.
    /// A broken record must never hold a pass.
    pub(super) fn read(
        text: &str,
        now: Duration,
    ) -> Option<Self> {
        let mut fields = text.strip_suffix('\n')?.split(' ');
        if fields.next()? != VERSION {
            return None;
        }
        let opened: Duration = boot_seconds(fields.next()?)?;
        let spent: Duration = Duration::from_millis(unsigned(fields.next()?)?);
        let stamp: &str = fields.next()?;
        if fields.next().is_some() || opened > now || stamp.contains(['\n', '\r']) {
            return None;
        }
        instant_of_iso(stamp)?;
        return Some(Self {
            opened,
            spent,
            stamp: String::from(stamp),
        });
    }
}

/// Return the largest line the writer can produce.
/// The reader allows one more byte to detect a record that grew during the read.
pub(super) fn maximum_line_bytes() -> u64 {
    let largest: Window = Window {
        opened: Duration::MAX,
        spent: Duration::from_millis(u64::MAX),
        stamp: now_iso(),
    };
    return largest.line().len() as u64;
}

/// Parse the unsigned decimal fields without accepting signed numbers.
fn unsigned(text: &str) -> Option<u64> {
    if !text.bytes().all(|byte| return byte.is_ascii_digit()) {
        return None;
    }
    return text.parse().ok();
}

/// Whole boot seconds or the writer's millisecond precision.
fn boot_seconds(text: &str) -> Option<Duration> {
    let (seconds, fraction): (&str, &str) = text.split_once('.').unwrap_or((text, "000"));
    if fraction.len() != "000".len() {
        return None;
    }
    let whole: Duration = Duration::from_secs(unsigned(seconds)?);
    return whole.checked_add(Duration::from_millis(unsigned(fraction)?));
}

/// What:
///  Charge a completed pass at its end,
///  opening a fresh account only when needed.
/// Why:
///  Rounding an elapsed fraction up keeps even a submillisecond pass chargeable.
///  A pass too long to represent spends the largest representable amount.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const spentMs = (stillOpen ? prior.spentMs : 0) + Math.ceil(elapsedMs);
/// ```
pub(super) fn charge(
    previous: Option<Window>,
    ended: Duration,
    elapsed: Duration,
    period: Duration,
) -> Window {
    let mut window: Window = previous
        .filter(|old| return old.open_at(ended, period))
        .unwrap_or_else(|| {
            return Window {
                opened: Duration::new(
                    ended.as_secs(),
                    ended.subsec_millis() * MILLISECOND.subsec_nanos(),
                ),
                spent: Duration::ZERO,
                stamp: now_iso(),
            };
        });
    let milliseconds: u128 = elapsed.as_nanos().div_ceil(MILLISECOND.as_nanos());
    let spent: u128 = window.spent.as_millis().saturating_add(milliseconds);
    window.spent = Duration::from_millis(u64::try_from(spent).unwrap_or(u64::MAX));
    return window;
}

#[cfg(test)]
#[path = "pass_budget_record_tests.rs"]
mod tests;
