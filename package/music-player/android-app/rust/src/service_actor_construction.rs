//! Construction of the Android cache actor's mutable state.
//!
//! What:
//! This method extends `ActorState` with the one constructor that fills every field,
//! including the quiet keystore source,
//! retry clock and worker answer sink.
//! Why:
//! production and tests need one construction path with an initially unknown answer,
//! and moving it out of `service_actor.rs` keeps that file under its line budget.

/// Import the hash map that holds the dirty overlay and registered views.
use std::collections::HashMap;

/// Import shared encrypted peak-cache types and retry clock from `truepeak-core`.
use truepeak_core::{
    KeystoreAnswer,
    KeystoreRetryClock,
    PrivacyCacheLibrary,
};

/// Import the quiet keystore source and answer sink types.
use crate::service_keystore::{
    KeystoreAnswerSink,
    KeystoreSource,
};

/// Import the actor state this constructor builds.
use super::ActorState;

/// Construction of actor state with its initial keystore answer and quiet source.
impl ActorState {
    /// What:
    ///     `ActorState::new` builds actor state with the library,
    ///     keystore answer,
    ///     retry clock and worker answer sink one service run supplies.
    /// Why:
    ///     production and tests construct the same fields once,
    ///     including an initially unknown answer whose first quiet ask runs on a worker.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(library, keystore, known, source, clock, sink): ActorState { /* fields */ }
    /// ```
    pub(crate) fn new(
        library: Option<PrivacyCacheLibrary>,
        keystore: KeystoreAnswer,
        keystore_known: bool,
        keystore_source: KeystoreSource,
        retry_clock: KeystoreRetryClock,
        keystore_answer_sink: KeystoreAnswerSink,
    ) -> Self {
        return Self {
            library,
            unlocked: false,
            opened: None,
            views: HashMap::new(),
            keystore,
            keystore_known,
            keystore_source,
            retry_clock,
            keystore_retry: None,
            keystore_unreachable_exhausted: false,
            keystore_initial_pending: None,
            next_keystore_ask: 1,
            keystore_answer_sink,
            pending_reseal: None,
            dirty: HashMap::new(),
            first_dirty: None,
            last_dirty: None,
            pending_read_ahead: None,
            #[cfg(test)]
            track_lookups: 0,
        };
    }
}
