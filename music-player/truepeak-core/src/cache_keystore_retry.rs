//! Quiet keystore retry timing and its test clock (behind `service`).
//!
//! What:
//! `KeystoreRetry` tracks one unreachable-window retry schedule,
//! `KeystoreRetryStep` says what the actor should do at a supplied time,
//! `KeystoreRetryClock` supplies either monotone production time or a test time another thread moves,
//! and two constants bound how long retries last and how far apart they run.
//! Why:
//! design section 8a keeps an unreachable keystore asking quietly for about five seconds,
//! both apps share the same schedule,
//! and tests move a clock instead of sleeping.

/// Import the shared per-attempt counter a test clock moves from another thread.
use std::sync::Arc;
/// Import the atomic cell a test clock reads and moves.
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};
/// Import the monotone origin and the duration type retries are measured in.
use std::time::{
    Duration,
    Instant,
};

/// What:
///     `KEYSTORE_RETRY_WINDOW` is how long an unreachable keystore is retried before it is treated as lost.
/// Why:
///     design section 8a says "retried quietly for about 5 seconds",
///     so one named duration bounds the whole retry sequence on both apps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEYSTORE_RETRY_WINDOW = 5_000;
/// ```
pub const KEYSTORE_RETRY_WINDOW: Duration = Duration::from_secs(5);

/// What:
///     `KEYSTORE_RETRY_SPACING` is the wait from one quiet call finishing to the next retry.
/// Why:
///     one second fits a few calls inside the five-second window while leaving each call its three-second bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEYSTORE_RETRY_SPACING = 1_000;
/// ```
pub const KEYSTORE_RETRY_SPACING: Duration = Duration::from_secs(1);

/// One action the retry schedule asks the actor to take at a supplied time.
/// What:
///     `KeystoreRetryStep` is either waiting for the next due time,
///     starting one numbered quiet call,
///     or having exhausted the retry window.
/// Why:
///     the actor decides whether to spawn a call or run the lost fallback from this value,
///     without the schedule itself reading a clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeystoreRetryStep = "wait" | { call: number } | "exhausted";
/// ```
pub enum KeystoreRetryStep {
    /// No retry call is due at the supplied time.
    Wait,
    /// One quiet call with this attempt number is due now.
    Call(
        /// Attempt number checked when its answer comes back.
        u64,
    ),
    /// The retry window ended without an answer that settles the keystore.
    Exhausted,
}

/// What:
///     `KeystoreRetry` tracks one retry window:
///     when it began,
///     when the next quiet call is due,
///     and which attempt is in flight.
/// Why:
///     the schedule takes the current time as an argument,
///     so production uses a monotone clock and tests move their own clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeystoreRetry = { startedAt: Duration; nextAttemptAt: Duration; inFlight: number | null; nextAttempt: number };
/// ```
pub struct KeystoreRetry {
    /// Time the first unreachable answer began this retry window.
    started_at: Duration,
    /// Time the next quiet call becomes due.
    next_attempt_at: Duration,
    /// Attempt number whose worker is in flight,
    /// if any.
    in_flight_attempt: Option<u64>,
    /// Number the next quiet call receives.
    next_attempt: u64,
}

/// Methods of the pure retry schedule.
impl KeystoreRetry {
    /// What:
    ///     `KeystoreRetry::start` begins a retry window at `now`.
    /// Why:
    ///     the first retry waits one spacing after the initial unreachable answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static start(now: Duration): KeystoreRetry { return { startedAt: now, nextAttemptAt: now + SPACING, inFlight: null, nextAttempt: 1 }; }
    /// ```
    pub fn start(now: Duration) -> Self {
        return Self {
            started_at: now,
            next_attempt_at: now + KEYSTORE_RETRY_SPACING,
            in_flight_attempt: None,
            next_attempt: 1,
        };
    }

    /// What:
    ///     `step` reports what the schedule wants at `now` and marks a started call in flight.
    /// Why:
    ///     the actor asks at every timer wake and every test tick,
    ///     and one attempt never overlaps another.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// step(now: Duration): KeystoreRetryStep {
    ///   if (this.inFlight !== null) return "wait";
    ///   if (now >= this.startedAt + WINDOW) return "exhausted";
    ///   if (now < this.nextAttemptAt) return "wait";
    ///   const attempt = this.nextAttempt++; this.inFlight = attempt; return { call: attempt };
    /// }
    /// ```
    pub fn step(
        &mut self,
        now: Duration,
    ) -> KeystoreRetryStep {
        if self.in_flight_attempt.is_some() {
            return KeystoreRetryStep::Wait;
        }
        if now >= self.started_at + KEYSTORE_RETRY_WINDOW {
            return KeystoreRetryStep::Exhausted;
        }
        if now < self.next_attempt_at {
            return KeystoreRetryStep::Wait;
        }
        let attempt = self.next_attempt;
        self.next_attempt += 1;
        self.in_flight_attempt = Some(attempt);
        return KeystoreRetryStep::Call(attempt);
    }

    /// What:
    ///     `accepts` tells whether an answer belongs to the attempt this schedule has in flight.
    /// Why:
    ///     a late answer from a cancelled or replaced retry must not change the store's answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// accepts(attempt: number): boolean { return this.inFlight === attempt; }
    /// ```
    pub fn accepts(
        &self,
        attempt: u64,
    ) -> bool {
        return self.in_flight_attempt == Some(attempt);
    }

    /// What:
    ///     `finish_attempt` clears the in-flight attempt and sets the next spacing after `now`.
    /// Why:
    ///     retries are spaced from when the call finished,
    ///     and a slow bounded call leaves room for at most one later retry before the window closes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finishAttempt(now: Duration): void { this.inFlight = null; this.nextAttemptAt = now + SPACING; }
    /// ```
    pub fn finish_attempt(
        &mut self,
        now: Duration,
    ) {
        self.in_flight_attempt = None;
        self.next_attempt_at = now + KEYSTORE_RETRY_SPACING;
    }

    /// What:
    ///     `wake_at` names the next time the schedule needs a timer wake,
    ///     if any.
    /// Why:
    ///     an in-flight call wakes the actor with its answer,
    ///     while an idle schedule needs a timer at its next due time or window end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wakeAt(): Duration | null {
    ///   if (this.inFlight !== null) return null;
    ///   return Math.min(this.nextAttemptAt, this.startedAt + WINDOW);
    /// }
    /// ```
    pub fn wake_at(&self) -> Option<Duration> {
        if self.in_flight_attempt.is_some() {
            return None;
        }
        let deadline = self.started_at + KEYSTORE_RETRY_WINDOW;
        return Some(self.next_attempt_at.min(deadline));
    }
}

/// What:
///     `KeystoreRetryClock` reads the monotone time retries use,
///     either from `Instant` in production or from a shared test cell.
/// Why:
///     retry deadlines need the same clock in the actor and its tests,
///     and tests move their cell without sleeping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class KeystoreRetryClock {
///   now(): Duration { ... }
///   instantAt(at: Duration): Instant | null { ... }
/// }
/// ```
#[derive(Clone)]
pub struct KeystoreRetryClock {
    /// Monotone moment production counts retry time from.
    origin: Instant,
    /// Shared test time in nanoseconds when this clock is a test clock.
    manual_nanos: Option<Arc<AtomicU64>>,
}

/// Methods that read or move the retry clock.
impl KeystoreRetryClock {
    /// What:
    ///     `KeystoreRetryClock::production` starts a clock at the current monotone moment.
    /// Why:
    ///     production actors measure retry spacing and the retry window from here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static production(): KeystoreRetryClock { return { origin: performance.now() }; }
    /// ```
    pub fn production() -> Self {
        return Self {
            origin: Instant::now(),
            manual_nanos: None,
        };
    }

    /// What:
    ///     `KeystoreRetryClock::manual` starts a test clock at zero that another thread can move.
    /// Why:
    ///     retry tests in either app advance time explicitly instead of sleeping.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static manual(): KeystoreRetryClock { return { manual: new AtomicU64(0) }; }
    /// ```
    pub fn manual() -> Self {
        return Self {
            origin: Instant::now(),
            manual_nanos: Some(Arc::new(AtomicU64::new(0))),
        };
    }

    /// What:
    ///     `now` returns the elapsed time on this clock.
    /// Why:
    ///     the retry schedule asks it whether another attempt or the window end is due.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// now(): Duration { return this.manual ? this.manual.load() : now() - this.origin; }
    /// ```
    pub fn now(&self) -> Duration {
        if let Some(cell) = &self.manual_nanos {
            return Duration::from_nanos(cell.load(Ordering::SeqCst));
        }
        return self.origin.elapsed();
    }

    /// What:
    ///     `instant_at` turns a retry clock time into the real instant the actor waits for,
    ///     or `None` for a manual test clock.
    /// Why:
    ///     production needs the actor loop to wake at the retry deadline while tests drive time with a tick.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// instantAt(at: Duration): number | null { return this.manual ? null : this.origin + at; }
    /// ```
    pub fn instant_at(
        &self,
        at: Duration,
    ) -> Option<Instant> {
        if self.manual_nanos.is_some() {
            return None;
        }
        return Some(self.origin + at);
    }

    /// What:
    ///     `set_manual` moves a manual test clock to `elapsed`.
    /// Why:
    ///     tests choose the exact time they want the retry schedule to observe.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setManual(elapsed: Duration): void { if (this.manual) this.manual.store(elapsed); }
    /// ```
    pub fn set_manual(
        &self,
        elapsed: Duration,
    ) {
        if let Some(cell) = &self.manual_nanos {
            cell.store(elapsed.as_nanos() as u64, Ordering::SeqCst);
        }
    }
}

/// Register this module's unit tests from its sidecar test file.
/// What:
///     `#[cfg(test)]` and `#[path = "cache_keystore_retry_tests.rs"]` load
///     the test-only child module from a sibling file.
/// Why:
///     sidecar tests stay out of this file's code-line budget and reach private
///     schedule state without expanding the public surface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // if (test) import "./cache_keystore_retry_tests.ts";
/// ```
#[cfg(test)]
#[path = "cache_keystore_retry_tests.rs"]
mod tests;
