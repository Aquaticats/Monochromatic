//! Mutable state owned by the true-peak service actor thread.
//!
//! The actor keeps the encrypted cache library,
//! the registered Android view metadata,
//! the dirty read-your-writes overlay,
//! and the debounce timestamps for automatic saves.
//! All methods run only on the actor thread,
//! so no lock protects this state.

/// Import the hash map that holds the dirty read-your-writes overlay and registered views.
use std::collections::HashMap;
/// Import the bounded queue sender held by selection wait replies.
use std::sync::mpsc::SyncSender;
/// Import the instant and elapsed-duration types for save timestamps and request wait deadlines.
use std::time::{
    Duration,
    Instant,
};

/// Import the queued write and forget payloads host tests pass to the actor directly.
#[cfg(test)]
use crate::service::{
    Forget,
    Write,
};
/// Import the quiet keystore source and worker answer sink the actor retry state holds.
use crate::service_keystore::{
    KeystoreAnswerSink,
    KeystoreSource,
};
/// Import the decision kind host tests build for seeded records.
#[cfg(test)]
use truepeak_core::DecisionKind;
/// Import shared encrypted peak-cache types from `truepeak-core`.
use truepeak_core::{
    Decision,
    GainsOfTracksHeldInMemory,
    GainsOfTracksReader,
    KeystoreAnswer,
    KeystoreRetry,
    KeystoreRetryClock,
    PrivacyCacheLibrary,
    PrivacyCacheListed,
    cache_flow::{
        Opened,
        Track,
    },
    gain_ranking::GainRanking,
};

/// Import the selected-open state the actor holds for waiting requests.
use crate::service::SelectedOpenState;
/// Import the registered view's actor-side state.
use crate::service_views::UnitView;

/// Construction of the actor state.
#[path = "service_actor_construction.rs"]
mod construction;
/// Attempting finished folders' time locks while Android lists the library.
#[path = "service_actor_folder_locks.rs"]
mod folder_locks;
/// Filling and maintaining the in-memory table of track gains.
#[path = "service_actor_gain_table.rs"]
mod gain_table;
/// Priority fill steps for the in-memory table of track gains.
#[path = "service_actor_gain_table_fill.rs"]
mod gain_table_fill;
/// Library slices,
/// record preload and lock clearing for the in-memory table of track gains.
#[path = "service_actor_gain_table_library.rs"]
mod gain_table_library;
/// Measurement updates,
/// view maintenance and startable key derivation for the gain table.
#[path = "service_actor_gain_table_updates.rs"]
mod gain_table_updates;
/// Quiet keystore asks,
/// retries and answer handling for the actor.
#[path = "service_actor_keystore.rs"]
mod keystore;
/// Reseal worker scheduling and completion for lock-recovered cache secrets.
#[path = "service_actor_keystore_reseal.rs"]
mod keystore_reseal;
/// Applying a new memory limit to the open cache and gain table.
#[path = "service_actor_memory_limit.rs"]
mod memory_limit;
/// Page lookups for the actor.
#[path = "service_actor_pages.rs"]
mod pages;
/// Read-ahead window work for the actor.
#[path = "service_actor_read_ahead.rs"]
mod read_ahead;
/// The read-ahead window around one screen.
#[path = "service_actor_read_ahead_window.rs"]
mod read_ahead_window;
/// Cache record reads,
/// writes,
/// and dirty-overlay mutations on the actor thread.
#[path = "service_actor_records.rs"]
mod records;
/// Save scheduling and flushing for the actor.
#[path = "service_actor_saving.rs"]
mod saving;
/// Selected-track opening and unlock waits for the actor.
#[path = "service_actor_selection.rs"]
mod selection;
/// View registration,
/// relocking and observation for the actor.
#[path = "service_actor_view_registration.rs"]
mod view_registration;
/// View registration and lock operations for the actor.
#[path = "service_actor_views.rs"]
mod views;

/// Stable in-memory key for the dirty overlay (never persisted to disk).
fn dirty_key(listed: &PrivacyCacheListed) -> String {
    let folder = listed.folder.last().map_or("", String::as_str);
    return format!("{folder}\0{}", listed.name);
}

/// Return the cached decision held by one looked-up track record.
fn track_measured(track: Track) -> Option<Decision> {
    return track.measured;
}

/// Mutable state owned exclusively by the actor thread.
pub(crate) struct ActorState {
    /// The opened encrypted cache library,
    /// or `None` when the cache runs degraded.
    pub(crate) library: Option<PrivacyCacheLibrary>,
    /// Whether the working generation has been unlocked with the keystore answer.
    pub(crate) unlocked: bool,
    /// How the working generation last opened,
    /// for tests and diagnostics.
    pub(crate) opened: Option<Opened>,
    /// Registered Android views keyed by their unit identity.
    pub(crate) views: HashMap<String, UnitView>,
    /// The latest normalized keystore answer this launch received.
    pub(crate) keystore: KeystoreAnswer,
    /// Whether the first quiet keystore answer has arrived or a test supplied one up front.
    pub(crate) keystore_known: bool,
    /// Source of each quiet keystore answer,
    /// called only on worker threads.
    pub(crate) keystore_source: KeystoreSource,
    /// Clock the shared retry schedule reads,
    /// monotone in production and moved by tests.
    pub(crate) retry_clock: KeystoreRetryClock,
    /// Active quiet retry schedule after an unreachable answer,
    /// if any.
    pub(crate) keystore_retry: Option<KeystoreRetry>,
    /// Whether the retry window already ended unreachable for the latest answer.
    pub(crate) keystore_unreachable_exhausted: bool,
    /// Identifier of the first quiet ask still in flight,
    /// if any.
    pub(crate) keystore_initial_pending: Option<u64>,
    /// Number the next first quiet ask receives.
    pub(crate) next_keystore_ask: u64,
    /// Sink that carries a worker's quiet answer back to the actor.
    pub(crate) keystore_answer_sink: KeystoreAnswerSink,
    /// The secret unlock asked Kotlin to reseal until a worker reports a written seal.
    pub(crate) pending_reseal: Option<[u8; 32]>,
    /// Attempt number of the seal worker in flight,
    /// if any.
    pub(crate) reseal_in_flight: Option<u64>,
    /// Number the next seal attempt receives.
    pub(crate) next_reseal_attempt: u64,
    /// Clock time when a failed seal is retried,
    /// if any.
    pub(crate) reseal_retry_at: Option<Duration>,
    /// Seals that failed one after another,
    /// which decides how long the next wait is.
    pub(crate) reseal_failures: u32,
    /// Whether the platform keystore call behind the last Unreachable answer is still running.
    pub(crate) keystore_call_running: bool,
    /// The unseen walk whose exact times are awaited,
    /// if any;
    /// the service runs one at a time.
    pub(crate) pending_walk: Option<folder_locks::PendingWalk>,
    /// Attempt number of a late keystore ask in flight after the retry window,
    /// if any.
    pub(crate) keystore_late_attempt: Option<u64>,
    /// Clock time when a late keystore ask is due while the platform call still runs.
    pub(crate) keystore_late_next_at: Option<Duration>,
    /// What:
    ///     Selected-open requests whose reply waits for the cache to unlock or the keystore to settle,
    ///     each paired with the retry-clock deadline after which it answers `Locked`.
    /// Why:
    ///     A Play request that finds the cached selection locked waits off the main thread for this reply,
    ///     and its own deadline bounds that wait even when a keystore call never returns.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pendingSelectionOpens: Array<[Uint8Array, Reply, Duration]>;
    /// ```
    pub(crate) pending_selection_opens: Vec<(Vec<u8>, SyncSender<SelectedOpenState>, Duration)>,
    /// What:
    ///     Unlock waiters whose reply waits for the cache to unlock or the keystore to settle locked,
    ///     each paired with the retry-clock deadline after which it answers `false`.
    /// Why:
    ///     A gain lookup during a file open waits for the cache to unlock without blocking the actor thread,
    ///     and its own deadline bounds that wait even when a keystore call never returns.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pendingUnlockWaiters: Array<[Reply, Duration]>;
    /// ```
    pub(crate) pending_unlock_waiters: Vec<(SyncSender<bool>, Duration)>,
    /// Read-your-writes overlay keyed by track path,
    /// holding the size,
    /// mtime and decision.
    pub(crate) dirty: HashMap<String, (u64, i128, Option<Decision>)>,
    /// Timestamp of the oldest unsaved write,
    /// or `None` when the overlay is clean.
    pub(crate) first_dirty: Option<Instant>,
    /// Timestamp of the most recent unsaved write,
    /// or `None` when the overlay is clean.
    pub(crate) last_dirty: Option<Instant>,
    /// Read-ahead work waiting for the actor thread to be idle.
    pub(crate) pending_read_ahead: Option<read_ahead_window::PendingReadAhead>,
    /// What:
    ///     The in-memory table of track gains this actor alone writes.
    /// Why:
    ///     A track start reads its saved gain from memory without waiting for the actor,
    ///     while the actor keeps the table current as measurements arrive.
    pub(crate) gain_table: GainsOfTracksHeldInMemory,
    /// What:
    ///     Reader handle onto the same gain table,
    ///     used for lookups and host tests.
    /// Why:
    ///     A lock-free reader answers whether a key already has an entry before a removal copies a snapshot.
    pub(crate) gain_table_reader: GainsOfTracksReader,
    /// What:
    ///     Decision-kind ranking and music-folder levels kept beside the gain table.
    pub(crate) gain_ranking: GainRanking,
    /// What:
    ///     Progress of filling the gain table from cache records.
    /// Why:
    ///     The actor fills one slice per idle step so queued requests are answered between them.
    pub(crate) gain_table_fill: gain_table::GainTableFill,
    /// What:
    ///     Resident cache cap in bytes currently in force for the library and gain table.
    /// Why:
    ///     A memory-limit change compares the new cap with this one to tell a raise from a lowering.
    pub(crate) memory_cap: usize,
    /// What:
    ///     Transient sort budget in bytes currently in force for the library.
    /// Why:
    ///     A memory-limit change records the transient budget beside the cap it came with.
    pub(crate) memory_transient: usize,
    /// What:
    ///     When this service actor started.
    /// Why:
    ///     The once-per-launch fill log names the milliseconds elapsed since service start.
    pub(crate) service_started: Instant,
    /// Count of single-track lookups in host tests.
    #[cfg(test)]
    pub(crate) track_lookups: usize,
    /// Count of table-fill rows visited in host tests,
    /// held or not.
    #[cfg(test)]
    pub(crate) gain_rows_visited: usize,
    /// Count of table-fill rows looked up in host tests.
    #[cfg(test)]
    pub(crate) gain_rows_looked_up: usize,
    /// Count of cache-records preload calls in host tests.
    #[cfg(test)]
    pub(crate) preload_calls: usize,
    /// Count of startable keys derived in host tests,
    /// including page rows,
    /// the saved track and visible Search rows.
    #[cfg(test)]
    pub(crate) startable_keys_built: usize,
    /// Count of old view rows copied during view re-registration in host tests.
    #[cfg(test)]
    pub(crate) view_rows_copied: usize,
    /// Count of failed save attempts during a memory-limit change in host tests.
    #[cfg(test)]
    pub(crate) memory_limit_save_failures: usize,
    /// Count of finished folder lock attempts the actor ran in host tests.
    #[cfg(test)]
    pub(crate) folder_lock_attempts: usize,
}

/// Cache operations performed on the actor thread.
impl ActorState {
    /// Report whether an unseen walk that will report exact times is still pending.
    pub(super) fn has_pending_walk(&self) -> bool {
        return self.pending_walk.is_some();
    }

    /// Report whether unlocking must not start a new generation and waiting requests stay pending.
    pub(super) fn unlock_wait_blocked(&self) -> bool {
        return self.keystore_call_running || self.has_pending_walk();
    }
}

/// Host tests of the Android service's early folder time-lock attempts.
#[cfg(test)]
#[path = "service_folder_locks_tests.rs"]
mod folder_lock_tests;
/// Host tests of the Android service's in-memory table of track gains.
#[cfg(test)]
#[path = "service_gain_table_tests.rs"]
mod gain_table_tests;
/// Host tests of the Android service's quiet keystore retries.
#[cfg(test)]
#[path = "service_keystore_tests.rs"]
mod keystore_tests;
/// Host tests of the Android service's page reads.
#[cfg(test)]
#[path = "service_page_tests.rs"]
mod page_tests;
/// Host tests of the Android service's selected-track opening waits.
#[cfg(test)]
#[path = "service_selection_tests.rs"]
mod selection_tests;
/// Host tests of the Android service's lock recovery.
#[cfg(test)]
#[path = "service_locks_tests.rs"]
mod tests;
