//! The encrypted peak-cache service actor.
//!
//! A dedicated `std::thread` owns the `truepeak_core::PrivacyCacheLibrary` stored under `config_dir/peak-cache/`.
//! Reads drain strictly ahead of writes,
//! and unsaved writes flush automatically ~2 seconds after the last write,
//! at most 10 seconds after the first unsaved write,
//! when unsaved bytes cross the budget threshold,
//! on explicit `Flush`,
//! and on shutdown.
//! No async runtime is required.

/// Import the owned path type for queue requests.
use std::path::PathBuf;
/// Import shared ownership for the queues and actor spawn.
use std::sync::Arc;
/// Import thread spawning.
use std::thread;
/// Import the duration type for debounced automatic saves.
use std::time::Duration;

/// Import the cached decision type carried by requests and replies.
use truepeak_core::Decision;
/// Import the in-memory gain table and the lock-free reader the handle clones.
use truepeak_core::{
    GainsOfTracksHeldInMemory,
    GainsOfTracksReader,
};
/// Import the cache budget so the gain table takes its share of the same cap.
use truepeak_core::cache_budget;
/// Import the keystore answer type passed by test-only actors.
use truepeak_core::KeystoreAnswer;
/// Import the quiet keystore source and retry clock types used by the spawn functions.
use self::keystore_retry::{
    KeystoreSource,
    RetryClock,
};

/// Save debounce delay after the most recent unsaved write (2 seconds).
const SAVE_DEBOUNCE: Duration = Duration::from_secs(2);
/// Maximum time unsaved writes may wait before forcing a save (10 seconds).
const SAVE_MAX_WAIT: Duration = Duration::from_secs(10);

/// What:
///     `pub(crate) struct PageLookup` carries one page lookup's per-path decisions and whether the page's records
///     were prefetched whole in one read.
/// Why:
///     The desktop sweep reports page rows and decides whether to look up the rest of a page depending on that flag;
///     wide pages stop after the screen rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PageLookup = { decisions: (Decision | null)[]; wholePage: boolean };
/// ```
#[derive(Clone, Debug, Default)]
pub(crate) struct PageLookup {
    /// One cached decision per requested path,
    /// in the requested order.
    pub(crate) decisions: Vec<Option<Decision>>,
    /// True when every requested catalog page was brought into the chunk cache whole by one page read.
    pub(crate) whole_page: bool,
    /// True when the store was open and unlocked for this lookup;
    /// false for a locked or closed cache,
    /// whose empty answer leaves rows unchanged.
    pub(crate) available: bool,
}

/// Re-export the read request list defined in the sibling file.
pub(super) use self::read_requests::Read;
/// What:
///     `pub(super) struct CacheReadStats { store_reads, path_lookups, folder_lock_attempts }` is a snapshot of the
///     actor's read counters.
/// Why:
///     A page read test subtracts two snapshots to prove a page costs one store read and no per-track lookup,
///     and the lock test counts how many finished folders tried their time locks in one walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CacheReadStats = { storeReads: [number, number, number]; pathLookups: number; folderLockAttempts: number };
/// ```
#[cfg(test)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct CacheReadStats {
    /// Cumulative `(read calls, bytes read, seeks)` of the record stores.
    pub(crate) store_reads: (u64, u64, u64),
    /// Count of single-path `get_path` lookups served.
    pub(crate) path_lookups: u64,
    /// Count of wide-page read-ahead rows still waiting in the actor's plan.
    pub(crate) read_ahead_pending: usize,
    /// Count of finished folders whose time locks this listing tried.
    pub(crate) folder_lock_attempts: u64,
    /// Count of visible-page lookups the actor served.
    pub(crate) page_lookups: u64,
    /// Count of path entries compact startable messages carried.
    pub(crate) startable_path_entries_received: u64,
    /// Count of paths the gain fill looked up in priority or library slices.
    pub(crate) gain_fill_paths_looked_up: u64,
    /// Count of catalog rows the rest-of-library fill visited,
    /// held or not.
    pub(crate) gain_fill_rows_visited: u64,
    /// Count of startable preferences the actor rebuilt from scratch.
    pub(crate) startable_keys_built: u64,
}

/// Spawn the actor thread for `root` (`None` runs degraded with no disk I/O).
    #[cfg(test)]
    pub(super) fn spawn(
        root: Option<PathBuf>,
        cleanup_legacy: bool,
        test_secret: Option<[u8; 32]>,
        memory_limit_mb: Option<usize>,
    ) -> (ReadSender, WriteSender, GainsOfTracksReader) {
        return spawn_with_events(
            root,
            cleanup_legacy,
            test_secret.map(KeystoreAnswer::Opened),
            crate::peakcache_events::noop_keystore_notice_sink(),
            memory_limit_mb,
        );
    }

/// Spawn the actor thread with an explicit test keystore answer and notice-event callback.
/// What:
///     `spawn_with_events` starts the actor with `test_answer` used instead of the OS keystore
///     and reports every keystore notice event through `events`.
/// Why:
///     production passes no test answer and the window's notice sink,
///     while restore tests need deterministic NeedsYou and Opened answers.
///
#[allow(clippy::needless_pass_by_value)]
pub(super) fn spawn_with_events(
    root: Option<PathBuf>,
    cleanup_legacy: bool,
    test_answer: Option<KeystoreAnswer>,
    events: crate::peakcache_events::KeystoreNoticeSink,
    memory_limit_mb: Option<usize>,
) -> (ReadSender, WriteSender, GainsOfTracksReader) {
    let (source, is_test) = match test_answer {
        Some(answer) => (keystore_retry::constant_keystore_source(answer), true),
        None => (keystore_retry::production_keystore_source(), false),
    };
    return spawn_with_keystore_source(
        root,
        cleanup_legacy,
        source,
        is_test,
        RetryClock::production(),
        events,
        memory_limit_mb,
    );
}

/// Spawn the actor thread with an explicit quiet keystore source and retry clock.
/// What:
///     `spawn_with_keystore_source` starts the actor with `source` answering quiet keystore calls
///     and `clock` driving retry time.
/// Why:
///     production uses the platform source and monotone clock,
///     while tests answer for the keystore and move their own clock.
///
#[allow(clippy::needless_pass_by_value)]
pub(super) fn spawn_with_keystore_source(
    root: Option<PathBuf>,
    cleanup_legacy: bool,
    source: KeystoreSource,
    is_test: bool,
    clock: RetryClock,
    events: crate::peakcache_events::KeystoreNoticeSink,
    memory_limit_mb: Option<usize>,
) -> (ReadSender, WriteSender, GainsOfTracksReader) {
        let shared = Arc::new(SharedQueues::new());
        let read_tx = ReadSender::new(&shared);
        let write_tx = WriteSender::new(&shared);
        // What:     Compute the cap from the saved memory limit and take the gain table's share from cache_budget::split.
        // Why:      The design bounds the table by the same cap and share the cache uses, and a chosen limit holds from
        //           the first opening before anything is filled.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [cap, transient] = memoryLimit.capAndTransient(memoryLimitMb);
        // const budget = cacheBudgetSplit(cap).gain_table;
        // ```
        let (cap, transient) = crate::memory_limit::cap_and_transient(memory_limit_mb);
        let gain_table_budget: usize = cache_budget::split(cap).gain_table;
        // What:     Build the single-writer table and take one reader handle for the CacheHandle.
        // Why:      The actor thread owns the writer while the controller's handle carries only reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const gains = GainsOfTracksHeldInMemory.new(gainTableBudget);
        // const gainsReader = gains.reader();
        // ```
        let gains = GainsOfTracksHeldInMemory::new(gain_table_budget);
        let gains_reader = gains.reader();
        // What:     Move the writer into the actor thread and keep the reader for the returning handles.
        // Why:      The single writer stays on the actor thread, and spawn returns a lock-free reader beside the senders.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // thread.spawn(() => run(root, cleanupLegacy, source, isTest, clock, shared, events, gains));
        // return [readTx, writeTx, gainsReader];
        // ```
        thread::spawn(move || {
            run::run(
                root,
                cleanup_legacy,
                source,
                is_test,
                clock,
                shared,
                events,
                gains,
                cap,
                transient,
            );
        });
        return (read_tx, write_tx, gains_reader);
    }

/// Re-export the queue types to the actor modules.
pub(super) use self::queues::{
    ReadSender,
    SharedQueues,
    Upsert,
    WakeSender,
    Write,
    WriteSender,
};
/// In-memory page listing catalog owned by the actor.
#[path = "peakcache_service/page_catalog.rs"]
mod page_catalog;
/// Read requests served strictly ahead of writes.
#[path = "peakcache_service/read_requests.rs"]
mod read_requests;
/// Mutable actor state and the read-side operations.
#[path = "peakcache_service/actor.rs"]
mod actor;
/// Listing-time lock attempts and end-of-listing fallback.
#[path = "peakcache_service/actor_listing.rs"]
mod actor_listing;
/// Sliced lock rebuilding from the actor's listings and the cache's records.
#[path = "peakcache_service/actor_relock.rs"]
mod actor_relock;
/// The cost of one renewal in a large listing,
/// measured by name.
#[cfg(test)]
#[path = "peakcache_service/relock_scale_tests.rs"]
mod relock_scale_tests;
/// Which tracks a renewal covers,
/// and whether one is due.
#[path = "peakcache_service/actor_relock_scope.rs"]
mod actor_relock_scope;
/// Quiet keystore retries and answer handling.
#[path = "peakcache_service/actor_keystore_retry.rs"]
mod actor_keystore_retry;
/// First quiet keystore ask and unlock-settled waiters.
#[path = "peakcache_service/actor_keystore_ask.rs"]
mod actor_keystore_ask;
/// Queue plumbing served by the actor loop.
#[path = "peakcache_service/queues.rs"]
mod queues;
/// Page listing,
/// refresh,
/// and cluster operations of the actor state.
#[path = "peakcache_service/actor_page_listing.rs"]
mod actor_page_listing;
/// Page lookup operations of the actor state.
#[path = "peakcache_service/actor_pages.rs"]
mod actor_pages;
/// Wide-page read-ahead planning and row execution.
#[path = "peakcache_service/read_ahead.rs"]
mod read_ahead;
/// Queued-work selection for the actor loop.
#[path = "peakcache_service/scheduling.rs"]
mod scheduling;
/// Write-side operations of the actor state.
#[path = "peakcache_service/actor_writes.rs"]
mod actor_writes;
/// Keystore notice events reported by the actor.
#[path = "peakcache_service/keystore_events.rs"]
mod keystore_events;
/// Quiet keystore retry timing and its test clock.
#[path = "peakcache_service/keystore_retry.rs"]
pub(crate) mod keystore_retry;
/// Actor loop and on-disk library opening.
#[path = "peakcache_service/run.rs"]
mod run;
/// Gain-table fill state,
/// startable ordering,
/// and memory-cap handling on the actor thread.
#[path = "peakcache_service/actor_gain_fill_order.rs"]
mod actor_gain_fill_order;
/// Gain-table recording,
/// preloading,
/// and bounded fill slices on the actor thread.
#[path = "peakcache_service/actor_gains.rs"]
mod actor_gains;
/// Gain-table decision ranking between the music folder and the private cache.
#[path = "peakcache_service/actor_gain_ranking.rs"]
mod actor_gain_ranking;

/// Unit tests for the encrypted peak-cache actor.
#[cfg(test)]
#[path = "peakcache_service_tests.rs"]
mod tests;

/// Unit tests for the actor's gain-table fill order and full-table stop.
#[cfg(test)]
#[path = "peakcache_service/actor_gains_tests.rs"]
mod actor_gains_tests;

/// What:
///     `mod cap_change_tests;` attaches the tests of the memory-limit actor message and opening limit.
/// Why:
///     The cap change touches the library,
///     the table and the preload schedule as one actor operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import "./peakcache_cap_change_tests";
/// ```
#[cfg(test)]
#[path = "peakcache_cap_change_tests.rs"]
mod cap_change_tests;
