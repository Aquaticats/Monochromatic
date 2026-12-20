//! Quiet keystore retry timing and its test clock.
//!
//! What:
//! `KeystoreSource` produces one quiet keystore answer on whichever worker thread calls it,
//! `RetryClock` gives the monotone time retries use,
//! and the constants bound how long retries last and how far apart they run.
//! Why:
//! design section 8a keeps an unreachable keystore asking quietly for about five seconds,
//! and tests move a clock instead of sleeping.

/// Import the shared ownership type that lets the actor and a worker share one keystore call.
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
///     `KeystoreSource` is a callable that reads one quiet keystore answer from any thread.
/// Why:
///     the actor delegates every quiet keystore call to a worker thread and tests answer for the keystore,
///     so both share this one callable type without a second report path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeystoreSource = () => KeystoreAnswer;
/// ```
pub(crate) type KeystoreSource = Arc<dyn Fn() -> KeystoreAnswer + Send + Sync>;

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
    let source: KeystoreSource = Arc::new(move || return answer);
    return source;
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
    let source: KeystoreSource = Arc::new(crate::peakcache::keystore::load_quiet);
    return source;
}
