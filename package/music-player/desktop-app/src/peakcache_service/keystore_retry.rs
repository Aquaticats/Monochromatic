//! Quiet keystore retry timing and its test clock.
//!
//! What:
//! `KeystoreSource` produces one quiet keystore answer on whichever worker thread calls it,
//! `RetryClock` gives the monotone time retries use,
//! and the constants bound how long retries last and how far apart they run.
//! Why:
//! design section 8a keeps an unreachable keystore asking quietly for about five seconds,
//! and tests move a clock instead of sleeping.

/// Import the shared ownership type a scripted test keystore source holds.
#[cfg(test)]
use std::sync::Arc;
/// Import the monotone origin and the duration type retries are measured in.
use std::time::{
    Duration,
    Instant,
};
/// Import the four-way quiet keystore answer shared with the cache crate.
use truepeak_core::KeystoreAnswer;
/// Import the atomic cell a test clock moves from another thread.
#[cfg(test)]
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};

/// What:
///     `KeystoreSource` produces one quiet keystore answer from any thread:
///     the platform adapter,
///     a constant test answer,
///     or a scripted test callable.
/// Why:
///     the actor delegates every quiet keystore call to a worker thread,
///     and tests answer for the keystore without touching the host keyring.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeystoreSource = { kind: "platform" } | { kind: "constant"; answer: KeystoreAnswer } | { kind: "scripted"; call: () => KeystoreAnswer };
/// ```
#[derive(Clone)]
pub(crate) enum KeystoreSource {
    /// Ask the platform keystore quietly.
    Platform,
    /// Answer with one constant test answer.
    Constant(
        /// Four-way answer this source returns.
        KeystoreAnswer,
    ),
    /// Run a test callable that answers each quiet call.
    #[cfg(test)]
    Scripted(
        /// Shared callable the test controls.
        Arc<dyn Fn() -> KeystoreAnswer + Send + Sync>,
    ),
}

/// Methods that read or build a quiet keystore source.
impl KeystoreSource {
    /// What:
    ///     `answer` reads one quiet keystore answer on the calling worker thread.
    /// Why:
    ///     one method hides whether the source is the platform keystore or a test answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// answer(): KeystoreAnswer { return this.kind === "platform" ? loadQuiet() : this.kind === "constant" ? this.answer : this.call(); }
    /// ```
    pub(crate) fn answer(&self) -> KeystoreAnswer {
        return match self {
            Self::Platform => crate::peakcache::keystore::load_quiet(),
            Self::Constant(answer) => *answer,
            #[cfg(test)]
            Self::Scripted(call) => call(),
        };
    }

    /// What:
    ///     `scripted` builds a test source from a callable.
    /// Why:
    ///     retry tests script successive answers without a platform keystore call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static scripted(call: () => KeystoreAnswer): KeystoreSource { return { kind: "scripted", call }; }
    /// ```
    #[cfg(test)]
    pub(crate) fn scripted<F>(call: F) -> Self
    where
        F: Fn() -> KeystoreAnswer + Send + Sync + 'static,
    {
        return Self::Scripted(Arc::new(call));
    }
}

/// What:
///     `KEYSTORE_RETRY_WINDOW` is how long an unreachable keystore is retried before it is treated as lost.
/// Why:
///     design section 8a says "retried quietly for about 5 seconds",
///     so one named duration bounds the whole retry sequence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEYSTORE_RETRY_WINDOW = 5_000;
/// ```
pub(crate) const KEYSTORE_RETRY_WINDOW: Duration = Duration::from_secs(5);

/// What:
///     `KEYSTORE_RETRY_SPACING` is the wait from one quiet call finishing to the next retry.
/// Why:
///     one second fits a few calls inside the five-second window while leaving each call its three-second bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEYSTORE_RETRY_SPACING = 1_000;
/// ```
pub(crate) const KEYSTORE_RETRY_SPACING: Duration = Duration::from_secs(1);

/// One action the retry schedule asks the actor to take at a supplied time.
/// What:
///     `RetryStep` is either waiting for the next due time,
/// starting one numbered quiet call,
/// or having exhausted the retry window.
/// Why:
///     the actor decides whether to spawn a call or run the lost fallback from this value,
///     without the schedule itself reading a clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RetryStep = "wait" | { call: number } | "exhausted";
/// ```
pub(crate) enum RetryStep {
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
pub(crate) struct KeystoreRetry {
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
    pub(crate) fn start(now: Duration) -> Self {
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
    /// step(now: Duration): RetryStep {
    ///   if (this.inFlight !== null) return "wait";
    ///   if (now >= this.startedAt + WINDOW) return "exhausted";
    ///   if (now < this.nextAttemptAt) return "wait";
    ///   const attempt = this.nextAttempt++; this.inFlight = attempt; return { call: attempt };
    /// }
    /// ```
    pub(crate) fn step(
        &mut self,
        now: Duration,
    ) -> RetryStep {
        if self.in_flight_attempt.is_some() {
            return RetryStep::Wait;
        }
        if now >= self.started_at + KEYSTORE_RETRY_WINDOW {
            return RetryStep::Exhausted;
        }
        if now < self.next_attempt_at {
            return RetryStep::Wait;
        }
        let attempt = self.next_attempt;
        self.next_attempt += 1;
        self.in_flight_attempt = Some(attempt);
        return RetryStep::Call(attempt);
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
    pub(crate) fn accepts(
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
    pub(crate) fn finish_attempt(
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
    pub(crate) fn wake_at(&self) -> Option<Duration> {
        if self.in_flight_attempt.is_some() {
            return None;
        }
        let deadline = self.started_at + KEYSTORE_RETRY_WINDOW;
        return Some(self.next_attempt_at.min(deadline));
    }
}

/// What:
///     `RetryClock` reads the monotone time retries use,
///     either from `Instant` in production or from a shared test cell.
/// Why:
///     retry deadlines need the same clock in the actor and its tests,
///     and tests move their cell without sleeping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RetryClock {
///   now(): Duration { ... }
///   instantAt(at: Duration): Instant | null { ... }
/// }
/// ```
#[derive(Clone)]
pub(crate) struct RetryClock {
    /// Monotone moment production counts retry time from.
    origin: Instant,
    /// Shared test time in nanoseconds when this clock is a test clock.
    #[cfg(test)]
    manual_nanos: Option<Arc<AtomicU64>>,
}

/// Methods that read or move the retry clock.
impl RetryClock {
    /// What:
    ///     `RetryClock::production` starts a clock at the current monotone moment.
    /// Why:
    ///     production actors measure retry spacing and the retry window from here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static production(): RetryClock { return { origin: performance.now() }; }
    /// ```
    pub(crate) fn production() -> Self {
        return Self {
            origin: Instant::now(),
            #[cfg(test)]
            manual_nanos: None,
        };
    }

    /// What:
    ///     `RetryClock::manual` starts a test clock at zero that another thread can move.
    /// Why:
    ///     retry tests advance time explicitly instead of sleeping.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static manual(): RetryClock { return { manual: new AtomicU64(0) }; }
    /// ```
    #[cfg(test)]
    pub(crate) fn manual() -> Self {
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
    pub(crate) fn now(&self) -> Duration {
        #[cfg(test)]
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
    pub(crate) fn instant_at(
        &self,
        at: Duration,
    ) -> Option<Instant> {
        #[cfg(test)]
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
    #[cfg(test)]
    pub(crate) fn set_manual(
        &self,
        elapsed: Duration,
    ) {
        if let Some(cell) = &self.manual_nanos {
            cell.store(elapsed.as_nanos() as u64, Ordering::SeqCst);
        }
    }
}

/// What:
///     `constant_keystore_source` builds a source that always returns `answer`.
/// Why:
///     tests with one deterministic answer and the existing test constructors need no platform call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const constantKeystoreSource = (answer: KeystoreAnswer): KeystoreSource => () => answer;
/// ```
pub(crate) fn constant_keystore_source(answer: KeystoreAnswer) -> KeystoreSource {
    return KeystoreSource::Constant(answer);
}

/// What:
///     `production_keystore_source` builds the source that asks the platform keystore quietly.
/// Why:
///     production actors and handles both delegate their quiet calls to the same platform adapter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const productionKeystoreSource = (): KeystoreSource => loadQuiet;
/// ```
pub(crate) fn production_keystore_source() -> KeystoreSource {
    return KeystoreSource::Platform;
}
