//! Quiet keystore sources for the desktop cache actor,
//! re-exporting the shared retry schedule from `truepeak-core`.
//!
//! What:
//! `KeystoreSource` produces one quiet keystore answer on whichever worker thread calls it,
//! while the retry schedule,
//! its constants and its test clock live in `truepeak-core` so both apps use one schedule.
//! Why:
//! design section 8a keeps an unreachable keystore asking quietly for about five seconds,
//! and tests move a clock instead of sleeping.

/// Import the shared ownership type a scripted test keystore source holds.
#[cfg(test)]
use std::sync::Arc;
/// Import the four-way quiet keystore answer shared with the cache crate.
use truepeak_core::KeystoreAnswer;

/// Re-export the shared retry window and spacing constants from `truepeak-core` for tests.
/// What:
///     the two durations name the whole retry sequence and the wait from one call's end to the next.
/// Why:
///     the desktop retry tests read the same schedule constraints as Android.
#[cfg(test)]
pub(crate) use truepeak_core::{
    KEYSTORE_RETRY_SPACING,
    KEYSTORE_RETRY_WINDOW,
};
/// Re-export the shared pure retry schedule from `truepeak-core`.
/// What:
///     `KeystoreRetry` tracks the five-second window and marks one attempt in flight.
/// Why:
///     the schedule lives in `truepeak-core` and desktop uses it without a copy.
pub(crate) use truepeak_core::KeystoreRetry;
/// Re-export the shared retry step result under the desktop module's `RetryStep` name.
/// What:
///     `RetryStep` says whether to wait,
///     make one numbered call,
///     or finish the window.
/// Why:
///     the actor loop matches this value without defining a second step type.
pub(crate) use truepeak_core::KeystoreRetryStep as RetryStep;
/// Re-export the shared retry clock under the desktop module's `RetryClock` name.
/// What:
///     `RetryClock` reads either monotone production time or a test cell another thread moves.
/// Why:
///     production and retry tests in the desktop actor use the shared clock type.
pub(crate) use truepeak_core::KeystoreRetryClock as RetryClock;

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
