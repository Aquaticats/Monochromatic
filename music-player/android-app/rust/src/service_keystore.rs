//! Quiet keystore sources and worker answers for the Android cache actor.
//!
//! What:
//! `KeystoreSource` produces one quiet keystore answer or seal from any worker thread,
//! `KeystoreCallOutcome` says whether the platform call behind that answer is still running after its bound,
//! `KeystoreWorkerAnswer` names an answer from the initial ask,
//! one numbered retry,
//! a late retry,
//! or a seal,
//! and `KeystoreAnswerSink` carries that answer back to the actor queue.
//! Why:
//! the Android keystore call must never run on the app's main thread or the cache actor thread,
//! while tests answer for the keystore without a device and move retry time themselves.

/// Import the shared ownership type each source and sink holds.
use std::sync::Arc;

/// Import the four-way quiet keystore answer shared with the cache crate.
use truepeak_core::KeystoreAnswer;

/// What:
///     `KeystoreCallOutcome` pairs one quiet keystore answer with whether the platform call is still running.
/// Why:
///     a call past its bound answers Unreachable so the actor stays responsive,
///     while the same call keeps running and the next retry joins it instead of losing its eventual answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeystoreCallOutcome = { answer: KeystoreAnswer; still_running: boolean };
/// ```
#[derive(Clone, Copy, Debug)]
pub(crate) struct KeystoreCallOutcome {
    /// Four-way answer this call produced,
    /// or Unreachable when its bound passed.
    pub(crate) answer: KeystoreAnswer,
    /// Whether the platform call behind the answer is still running on its own thread.
    pub(crate) still_running: bool,
}

/// Methods that build keystore call outcomes.
impl KeystoreCallOutcome {
    /// What:
    ///     `KeystoreCallOutcome::finished` builds an outcome from a call that returned its answer.
    /// Why:
    ///     constant sources and tests with an immediate answer need no still-running state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static finished(answer: KeystoreAnswer): KeystoreCallOutcome { return { answer, still_running: false }; }
    /// ```
    pub(crate) fn finished(answer: KeystoreAnswer) -> Self {
        return Self {
            answer,
            still_running: false,
        };
    }
}

/// What:
///     `KeystoreSource` produces one quiet keystore answer or seal on whichever worker thread calls it:
///     a fixed test answer,
///     or callables that ask and seal through the platform keystore.
/// Why:
///     the actor spawns one worker per call and never asks the keystore on the actor thread itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeystoreSource =
///   | { kind: "constant"; answer: KeystoreAnswer }
///   | { kind: "callback"; ask: () => KeystoreCallOutcome; seal: ((secret: Uint8Array) => boolean) | null };
/// ```
#[derive(Clone)]
pub(crate) enum KeystoreSource {
    /// Answer with one constant test answer and treat a seal as written.
    Constant(
        /// Four-way answer this source returns.
        KeystoreAnswer,
    ),
    /// Run callables on the worker thread that ask and seal the platform keystore.
    Callback {
        /// Shared callable the production bridge or a test controls.
        ask: Arc<dyn Fn() -> KeystoreCallOutcome + Send + Sync>,
        /// Shared callable that seals a recovered secret,
        /// or `None` for test sources with no seal.
        seal: Option<Arc<dyn Fn([u8; 32]) -> bool + Send + Sync>>,
    },
}

/// Methods that read or build a quiet keystore source.
impl KeystoreSource {
    /// What:
    ///     `KeystoreSource::constant` builds a source returning `answer` on every call.
    /// Why:
    ///     existing actor tests and the old service JNI entry need a deterministic answer without JNI.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static constant(answer: KeystoreAnswer): KeystoreSource { return { kind: "constant", answer }; }
    /// ```
    pub(crate) fn constant(answer: KeystoreAnswer) -> Self {
        return Self::Constant(answer);
    }

    /// What:
    ///     `KeystoreSource::callback` builds a production or test callback source from an answer closure.
    /// Why:
    ///     the JNI bridge wraps Kotlin's loader and scripted tests wrap their scripted answers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static callback(ask: () => KeystoreAnswer): KeystoreSource { ... }
    /// ```
    #[cfg(test)]
    pub(crate) fn callback<F>(ask: F) -> Self
    where
        F: Fn() -> KeystoreAnswer + Send + Sync + 'static,
    {
        return Self::Callback {
            ask: Arc::new(move || return KeystoreCallOutcome::finished(ask())),
            seal: None,
        };
    }

    /// What:
    ///     `KeystoreSource::callback_with_outcomes` builds a callback source whose answer says whether it still runs.
    /// Why:
    ///     tests drive a call past its bound and its later completion through this closure.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static callbackWithOutcomes(ask: () => KeystoreCallOutcome): KeystoreSource { ... }
    /// ```
    #[cfg(test)]
    pub(crate) fn callback_with_outcomes<F>(ask: F) -> Self
    where
        F: Fn() -> KeystoreCallOutcome + Send + Sync + 'static,
    {
        return Self::Callback {
            ask: Arc::new(ask),
            seal: None,
        };
    }

    /// What:
    ///     `KeystoreSource::callback_with_seal` builds the production bridge with both ask and seal callables.
    /// Why:
    ///     the actor calls Kotlin's loader for answers and its new seal method for a recovered secret.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static callbackWithSeal(ask, seal): KeystoreSource { ... }
    /// ```
    pub(crate) fn callback_with_seal<A, S>(
        ask: A,
        seal: S,
    ) -> Self
    where
        A: Fn() -> KeystoreCallOutcome + Send + Sync + 'static,
        S: Fn([u8; 32]) -> bool + Send + Sync + 'static,
    {
        return Self::Callback {
            ask: Arc::new(ask),
            seal: Some(Arc::new(seal)),
        };
    }

    /// What:
    ///     `answer` reads one quiet keystore outcome on the calling worker thread.
    /// Why:
    ///     the actor delegates the call to a spawned thread and receives the outcome through its sink.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// answer(): KeystoreCallOutcome { ... }
    /// ```
    pub(crate) fn answer(&self) -> KeystoreCallOutcome {
        return match self {
            Self::Constant(answer) => KeystoreCallOutcome::finished(*answer),
            Self::Callback {
                ask,
                ..
            } => ask(),
        };
    }

    /// What:
    ///     `can_seal` tells whether this source has a platform seal callable to run on a worker.
    /// Why:
    ///     test sources without a seal callback must not spawn seal workers that fill answer channels.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// canSeal(): boolean { return this.kind === "callback" && this.seal !== null; }
    /// ```
    pub(crate) fn can_seal(&self) -> bool {
        return match self {
            Self::Constant(_) => false,
            Self::Callback {
                seal,
                ..
            } => seal.is_some(),
        };
    }

    /// What:
    ///     `seal` writes one recovered secret under the platform wrapping key on the calling worker thread.
    /// Why:
    ///     the actor pushes a reseal request to a worker as soon as unlock recovers a secret.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seal(secret: Uint8Array): boolean { ... }
    /// ```
    pub(crate) fn seal(
        &self,
        secret: [u8; 32],
    ) -> bool {
        return match self {
            Self::Constant(_) => true,
            Self::Callback {
                seal,
                ..
            } => match seal {
                Some(write) => write(secret),
                None => true,
            },
        };
    }
}

/// What:
///     `KeystoreWorkerAnswer` identifies whether an answer belongs to the first ask,
///     one retry,
///     one late retry after the window,
///     or one seal attempt.
/// Why:
///     the actor drops a late answer whose ask id or attempt number is no longer current,
///     and matches each seal result to the secret it wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeystoreWorkerAnswer =
///   | { kind: "initial"; id: number; outcome: KeystoreCallOutcome }
///   | { kind: "retry"; attempt: number; outcome: KeystoreCallOutcome }
///   | { kind: "late"; attempt: number; outcome: KeystoreCallOutcome }
///   | { kind: "seal"; attempt: number; secret: Uint8Array; sealed: boolean };
/// ```
pub(crate) enum KeystoreWorkerAnswer {
    /// Outcome of the service's first quiet keystore ask.
    Initial {
        /// Identifier the actor checks before accepting the outcome.
        id: u64,
        /// Outcome the quiet call returned on its worker thread.
        outcome: KeystoreCallOutcome,
    },
    /// Outcome of one scheduled retry call.
    Retry {
        /// Attempt number the retry schedule marked in flight.
        attempt: u64,
        /// Outcome the quiet call returned on its worker thread.
        outcome: KeystoreCallOutcome,
    },
    /// Outcome of one late retry call after the retry window ended while the platform call was still running.
    Late {
        /// Attempt number the actor marked in flight for this late call.
        attempt: u64,
        /// Outcome the quiet call returned on its worker thread.
        outcome: KeystoreCallOutcome,
    },
    /// Result of one worker's attempt to seal a recovered secret.
    Seal {
        /// Attempt number the actor marked in flight for this seal.
        attempt: u64,
        /// Secret the worker tried to seal.
        secret: [u8; 32],
        /// Whether the platform keystore wrote the new seal.
        sealed: bool,
    },
}

/// What:
///     `KeystoreAnswerSink` carries one worker answer from its worker thread to the actor.
/// Why:
///     the production sink queues a read and wakes the actor,
///     while a test sink sends on a channel the test drains.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeystoreAnswerSink = (answer: KeystoreWorkerAnswer) => void;
/// ```
pub(crate) type KeystoreAnswerSink = Arc<dyn Fn(KeystoreWorkerAnswer) + Send + Sync>;

#[cfg(test)]
/// What:
///     `drop_answer` is the function behind the sink that ignores every worker answer.
/// Why:
///     tests that never start a quiet ask still need a sink value without inventing an empty closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const dropAnswer = (_answer: KeystoreWorkerAnswer): void => {};
/// ```
fn drop_answer(_answer: KeystoreWorkerAnswer) {}

#[cfg(test)]
/// What:
///     `noop_answer_sink` builds a sink that drops every worker answer.
/// Why:
///     existing host tests construct actor state with a deterministic answer and no worker ask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noopAnswerSink = (): KeystoreAnswerSink => () => {};
/// ```
pub(crate) fn noop_answer_sink() -> KeystoreAnswerSink {
    return Arc::new(drop_answer);
}
