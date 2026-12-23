//! What:
//!     Choosing how long the runtime may wait for the next event before waking.
//! Why:
//!     Waking every second costs processor time all day on a laptop.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function nextWakeMillis(input: WakeInput): number
//! ```

/// What:
///     `MAX_IDLE_WAIT_MILLIS` bounds an idle wake-up even when nothing is due.
/// Why:
///     Local date changes and cancelled work are noticed within five minutes at the latest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_IDLE_WAIT_MILLIS = 300000;
/// ```
pub const MAX_IDLE_WAIT_MILLIS: i64 = 300_000;

/// What:
///     `WakeInput` is every deadline that can make the runtime wake.
/// Why:
///     One pure function computes the wait from these plain numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WakeInput = { now: number; dirty: boolean; lastSave: number; nextFolder: number | null; nextReconcile: number | null; nextExpiry: number | null; missingRearm: boolean; scanInProgress: boolean; seedPending: boolean };
/// ```
pub struct WakeInput {
    /// Current Unix seconds.
    pub now: i64,
    /// Whether state has unsaved changes.
    pub dirty: bool,
    /// When state was last saved,
    /// Unix seconds.
    pub last_save: i64,
    /// The next time a folder check is due,
    /// Unix seconds.
    pub next_folder: Option<i64>,
    /// The next time reconciliation is due,
    /// Unix seconds.
    pub next_reconcile: Option<i64>,
    /// The next time an answer expires,
    /// Unix seconds.
    pub next_expiry: Option<i64>,
    /// Whether the watcher has roots to retry.
    pub missing_rearm: bool,
    /// Whether a folder scan is already running.
    pub scan_in_progress: bool,
    /// Whether the recent-refusal seed still needs retrying.
    pub seed_pending: bool,
    /// Whether any stored answer has an end time or restart end.
    pub has_ending_answer: bool,
    /// Whether a pop-up window or permission launcher is standing and must be watched.
    pub popup_watch: bool,
}

/// What:
///     `next_wake_millis` returns how long the loop may wait before calling tick.
/// Why:
///     The runtime sleeps until real work is due instead of waking every second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nextWakeMillis(input: WakeInput): number
/// ```
pub fn next_wake_millis(input: &WakeInput) -> u64 {
    let max_seconds: i64 = MAX_IDLE_WAIT_MILLIS / 1000;
    let mut earliest: i64 = input.now.saturating_add(max_seconds);
    if input.dirty {
        earliest = earliest.min(input.last_save.saturating_add(5));
    }
    if input.seed_pending {
        earliest = earliest.min(input.now.saturating_add(5));
    }
    if input.missing_rearm {
        earliest = earliest.min(input.now.saturating_add(2));
    }
    if input.scan_in_progress {
        earliest = earliest.min(input.now.saturating_add(5));
    }
    if input.has_ending_answer {
        earliest = earliest.min(input.now.saturating_add(5));
    }
    if input.popup_watch {
        earliest = earliest.min(input.now.saturating_add(1));
    }
    for deadline in [input.next_folder, input.next_reconcile, input.next_expiry]
        .into_iter()
        .flatten()
    {
        earliest = earliest.min(deadline);
    }
    let wait_seconds: i64 = earliest.saturating_sub(input.now).max(0);
    return u64::try_from(wait_seconds.saturating_mul(1000)).unwrap_or(u64::MAX);
}

/// What:
///     `mod tests` declares the sidecar schedule controls.
/// Why:
///     The idle wait rule is pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `schedule_tests.rs` beside `schedule.rs`.
/// ```
#[cfg(test)]
#[path = "schedule_tests.rs"]
mod tests;
