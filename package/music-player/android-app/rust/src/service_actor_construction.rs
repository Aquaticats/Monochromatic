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

/// Import shared encrypted peak-cache types,
/// retry clock and the gain table from `truepeak-core`.
use truepeak_core::{
    GainsOfTracksHeldInMemory,
    KeystoreAnswer,
    gain_ranking::GainRanking,
    KeystoreRetryClock,
    PrivacyCacheLibrary,
};
/// Import the cache budget for tests that build actor state with a budgeted table.
#[cfg(test)]
use truepeak_core::cache_budget;

/// Import the monotone instant used to time the once-per-launch fill log.
use std::time::Instant;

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
    ///     tests construct the same fields once with a budgeted table,
    ///     including an initially unknown answer whose first quiet ask runs on a worker.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(library, keystore, known, source, clock, sink): ActorState { /* fields */ }
    /// ```
    #[cfg(test)]
    pub(crate) fn new(
        library: Option<PrivacyCacheLibrary>,
        keystore: KeystoreAnswer,
        keystore_known: bool,
        keystore_source: KeystoreSource,
        retry_clock: KeystoreRetryClock,
        keystore_answer_sink: KeystoreAnswerSink,
    ) -> Self {
        // What:     Read the cache budget and derive the gain table's share with `cache_budget::split`.
        // Why:      Tests and callers without an explicit table use the same budgeted table production uses.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { gainTable } = cacheBudget.split(cacheBudget.current()[0]);
        // const table = GainsOfTracksHeldInMemory.new(gainTable);
        // ```
        let (cap, transient) = cache_budget::current();
        let gain_table: GainsOfTracksHeldInMemory =
            GainsOfTracksHeldInMemory::new(cache_budget::split(cap).gain_table);
        // What:     Delegate to the constructor that accepts the prepared gain table and initial cap.
        // Why:      One state layout serves production's shared reader and tests' default table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return ActorState.newWithGainTable(library, keystore, known, source, clock, sink, table, cap);
        // ```
        return Self::new_with_gain_table(
            library,
            keystore,
            keystore_known,
            keystore_source,
            retry_clock,
            keystore_answer_sink,
            gain_table,
            cap,
            transient,
        );
    }

    /// What:
    ///     `ActorState::new_with_gain_table` builds actor state around a caller-supplied gain table
    ///     whose lock-free reader another handle already holds.
    /// Why:
    ///     The service creates the table and its reader before the actor thread starts,
    ///     so the same table answers starts while the actor writes it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static newWithGainTable(library, keystore, known, source, clock, sink, gainTable): ActorState { /* fields */ }
    /// ```
    pub(crate) fn new_with_gain_table(
        library: Option<PrivacyCacheLibrary>,
        keystore: KeystoreAnswer,
        keystore_known: bool,
        keystore_source: KeystoreSource,
        retry_clock: KeystoreRetryClock,
        keystore_answer_sink: KeystoreAnswerSink,
        gain_table: GainsOfTracksHeldInMemory,
        memory_cap: usize,
        memory_transient: usize,
    ) -> Self {
        // What:     `let gain_table_reader = gain_table.reader();` clones a read handle before the writer moves in.
        // Why:      The actor keeps a reader for presence checks, and production's service handle keeps its own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reader = gainTable.reader();
        // ```
        let gain_table_reader: truepeak_core::GainsOfTracksReader = gain_table.reader();
        // What:     Return the actor state with the gain table, its reader, fresh fill progress and start time.
        // Why:      Every field starts empty, unlocked false, and the preload deferred until after unlock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { library, unlocked: false, opened: null, views: new Map(), keystore, /* ... */
        //   gain_table: gainTable, gain_table_reader: reader, gain_table_fill: GainTableFill.new(),
        //   service_started: performance.now() };
        // ```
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
            reseal_in_flight: None,
            next_reseal_attempt: 1,
            reseal_retry_at: None,
            reseal_failures: 0,
            keystore_call_running: false,
            pending_walk: None,
            keystore_late_attempt: None,
            keystore_late_next_at: None,
            pending_selection_opens: Vec::new(),
            pending_unlock_waiters: Vec::new(),
            dirty: HashMap::new(),
            first_dirty: None,
            last_dirty: None,
            pending_read_ahead: None,
            gain_table,
            gain_table_reader,
            gain_table_fill: super::gain_table::GainTableFill::new(),
            gain_ranking: GainRanking::new(),
            memory_cap,
            memory_transient,
            service_started: Instant::now(),
            #[cfg(test)]
            track_lookups: 0,
            #[cfg(test)]
            gain_rows_visited: 0,
            #[cfg(test)]
            gain_rows_looked_up: 0,
            #[cfg(test)]
            preload_calls: 0,
            #[cfg(test)]
            startable_keys_built: 0,
            #[cfg(test)]
            view_rows_copied: 0,
            #[cfg(test)]
            memory_limit_save_failures: 0,
            #[cfg(test)]
            folder_lock_attempts: 0,
        };
    }
}
