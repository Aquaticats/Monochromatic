//! Quiet keystore sources and worker answers for the Android cache actor.
//!
//! What:
//! `KeystoreSource` produces one quiet keystore answer from any worker thread,
//! `KeystoreWorkerAnswer` names an answer from the initial ask or one numbered retry,
//! and `KeystoreAnswerSink` carries that answer back to the actor queue.
//! Why:
//! the Android keystore call must never run on the app's main thread or the cache actor thread,
//! while tests answer for the keystore without a device and move retry time themselves.

/// Import the shared ownership type each source and sink holds.
use std::sync::Arc;

/// Import the four-way quiet keystore answer shared with the cache crate.
use truepeak_core::KeystoreAnswer;

/// What:
///     `KeystoreSource` produces one quiet keystore answer on whichever worker thread calls it:
///     a fixed test answer,
///     or a callable that asks the platform keystore through JNI.
/// Why:
///     the actor spawns one worker per call and never asks the keystore on the actor thread itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeystoreSource = { kind: "constant"; answer: KeystoreAnswer } | { kind: "callback"; ask: () => KeystoreAnswer };
/// ```
#[derive(Clone)]
pub(crate) enum KeystoreSource {
    /// Answer with one constant test answer.
    Constant(
        /// Four-way answer this source returns.
        KeystoreAnswer,
    ),
    /// Run a callable on the worker thread that asks the platform keystore.
    Callback(
        /// Shared callable the production bridge or a test controls.
        Arc<dyn Fn() -> KeystoreAnswer + Send + Sync>,
    ),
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
    ///     `KeystoreSource::callback` builds a production or test callback source.
    /// Why:
    ///     the JNI bridge wraps Kotlin's loader in a callable and scripted tests wrap their scripted answers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static callback(ask: () => KeystoreAnswer): KeystoreSource { return { kind: "callback", ask }; }
    /// ```
    pub(crate) fn callback<F>(ask: F) -> Self
    where
        F: Fn() -> KeystoreAnswer + Send + Sync + 'static,
    {
        return Self::Callback(Arc::new(ask));
    }

    /// What:
    ///     `answer` reads one quiet keystore answer on the calling worker thread.
    /// Why:
    ///     the actor delegates the call to a spawned thread and receives the answer through its sink.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// answer(): KeystoreAnswer { return this.kind === "constant" ? this.answer : this.ask(); }
    /// ```
    pub(crate) fn answer(&self) -> KeystoreAnswer {
        return match self {
            Self::Constant(answer) => *answer,
            Self::Callback(ask) => ask(),
        };
    }
}

/// What:
///     `KeystoreWorkerAnswer` identifies whether an answer belongs to the initial ask or one retry.
/// Why:
///     the actor drops a late answer whose ask id or attempt number is no longer current.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeystoreWorkerAnswer =
///   | { kind: "initial"; id: number; answer: KeystoreAnswer }
///   | { kind: "retry"; attempt: number; answer: KeystoreAnswer };
/// ```
pub(crate) enum KeystoreWorkerAnswer {
    /// Answer to the service's first quiet keystore ask.
    Initial {
        /// Identifier the actor checks before accepting the answer.
        id: u64,
        /// Answer the quiet call returned on its worker thread.
        answer: KeystoreAnswer,
    },
    /// Answer to one scheduled retry call.
    Retry {
        /// Attempt number the retry schedule marked in flight.
        attempt: u64,
        /// Answer the quiet call returned on its worker thread.
        answer: KeystoreAnswer,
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
