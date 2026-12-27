//! Opening,
//! folder-lock reporting and startable request queueing on the Android true-peak service handle.
//!
//! What:
//! These methods extend `TruePeakService` with spawning the actor thread,
//! reporting a finished folder's early locks,
//! queueing the end of an unseen walk,
//! queueing the player's startable-track message,
//! and the test-only actor hold.
//! Why:
//! The handle owns the shared queue and spawns the actor that applies those requests;
//! the other request queueing methods live in `service_handle_requests.rs`.

/// Import the path buffer passed to the spawned actor thread.
use std::path::PathBuf;
/// Import the shared queue owner both the handle and actor thread keep.
use std::sync::Arc;
/// Import the bounded reply channel primitives for the test-only actor hold.
#[cfg(test)]
use std::sync::mpsc;
/// Import OS thread spawning for the actor.
use std::thread;

/// Import the whole-MB to byte budget conversion shared with the actor's limit message.
use crate::service_memory_limit::memory_limit_budget;
/// Import shared encrypted peak-cache types and the gain table from `truepeak-core`.
use truepeak_core::{
    GainsOfTracksHeldInMemory,
    KeystoreAnswer,
    PrivacyCacheListed,
};

/// Import the queue and request types owned by the parent module.
use super::{
    FolderLockReport,
    Read,
    SharedQueues,
    StartableRequest,
    TruePeakService,
};
/// Import the quiet keystore source the actor asks on worker threads.
use crate::service_keystore::KeystoreSource;

/// Compare two reported row lists by every listed field,
/// including times.
fn same_rows(
    left: &[PrivacyCacheListed],
    right: &[PrivacyCacheListed],
) -> bool {
    if left.len() != right.len() {
        return false;
    }
    for (left_row, right_row) in left.iter().zip(right.iter()) {
        if left_row.folder != right_row.folder
            || left_row.name != right_row.name
            || left_row.size != right_row.size
            || left_row.mtime_ns != right_row.mtime_ns
            || left_row.btime_ns != right_row.btime_ns
        {
            return false;
        }
    }
    return true;
}

/// Open,
/// folder-lock report and startable request queueing on the service handle.
impl TruePeakService {
    /// Spawn the actor thread for `cache_root` with one already answered keystore result.
    pub(crate) fn open(
        cache_root: String,
        keystore: KeystoreAnswer,
    ) -> TruePeakService {
        return Self::spawn(
            cache_root,
            keystore,
            true,
            KeystoreSource::constant(keystore),
            None,
        );
    }

    /// Spawn the actor thread for `cache_root` with an initial memory limit and a quiet keystore source.
    pub(crate) fn open_with_source(
        cache_root: String,
        source: KeystoreSource,
        megabytes: Option<usize>,
    ) -> TruePeakService {
        return Self::spawn(
            cache_root,
            KeystoreAnswer::Unreachable,
            false,
            source,
            megabytes,
        );
    }

    /// Spawn one test service with an already answered keystore result and an initial memory limit.
    #[cfg(test)]
    pub(crate) fn open_with_limit(
        cache_root: String,
        keystore: KeystoreAnswer,
        megabytes: Option<usize>,
    ) -> TruePeakService {
        return Self::spawn(
            cache_root,
            keystore,
            true,
            KeystoreSource::constant(keystore),
            megabytes,
        );
    }

    /// Build the shared queues and spawn the actor loop for one service.
    fn spawn(
        cache_root: String,
        initial_answer: KeystoreAnswer,
        keystore_known: bool,
        source: KeystoreSource,
        megabytes: Option<usize>,
    ) -> TruePeakService {
        let shared = Arc::new(SharedQueues::new());
        let worker_shared = Arc::clone(&shared);
        // What:     Resolve the initial limit and derive the gain table's share with `cache_budget::split`.
        // Why:      A limit given before the service exists opens the cache and table under it from the first fill.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [cap, transient] = memoryLimitBudget(megabytes);
        // const gainTable = GainsOfTracksHeldInMemory.new(cacheBudget.split(cap).gainTable);
        // ```
        let (cap, transient): (usize, usize) = memory_limit_budget(megabytes);
        let gain_table: GainsOfTracksHeldInMemory =
            GainsOfTracksHeldInMemory::new(truepeak_core::cache_budget::split(cap).gain_table);
        // What:     Keep the initial cap on the handle in test builds for the pre-service limit check.
        // Why:      The test proves the cache service opened with the limit given before it existed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const openedWithCap = cap;
        // ```
        #[cfg(test)]
        let opened_with_cap: usize = cap;
        // What:     Clone a lock-free reader before the writer moves into the actor thread.
        // Why:      The handle answers starts at once while the actor thread fills and updates the table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const gainTableReader = gainTable.reader();
        // ```
        let gain_table_reader = gain_table.reader();
        thread::spawn(move || {
            crate::service_run::run(
                PathBuf::from(cache_root),
                initial_answer,
                keystore_known,
                source,
                worker_shared,
                cap,
                transient,
                gain_table,
            );
        });
        return TruePeakService {
            shared,
            gain_table_reader,
            #[cfg(test)]
            opened_with_cap,
        };
    }

    /// What:
    ///     `report_folder_locks` queues one finished folder's files for an early time-lock attempt and returns at once.
    /// Why:
    ///     The listing never waits for the cache actor,
    ///     and a report costs nothing once the cache is open.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reportFolderLocks(folder: string[], files: Listed[]): boolean {
    ///   if (this.isCacheOpen()) return true;
    ///   const guard = this.state.lock();
    ///   if (!guard.open || this.isCacheOpen()) return true;
    ///   coalesceOrPush(guard.folderLocks, { folder, files });
    ///   this.wake.notifyOne(); return false;
    /// }
    /// ```
    pub(crate) fn report_folder_locks(
        &self,
        folder: Vec<String>,
        files: Vec<PrivacyCacheListed>,
    ) -> bool {
        if self.shared.is_cache_open() {
            return true;
        }
        let report = FolderLockReport {
            folder,
            files,
        };
        let mut guard = self
            .shared
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if !guard.open || self.shared.is_cache_open() {
            return true;
        }
        // What:     Replace only a queued report with the same folder and the same rows, times included;
        //           keep every other report, however many are queued.
        // Why:      A same-name folder elsewhere or a whole-second report must never replace the exact one,
        //           and nothing is dropped while the cache is closed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const same = guard.folderLocks.find(q => q.folder === report.folder && sameRows(q.files, report.files));
        // if (same) Object.assign(same, report); else guard.folderLocks.push(report);
        // ```
        let mut matching: Option<usize> = None;
        for (index, queued) in guard.folder_locks.iter().enumerate() {
            if queued.folder == report.folder && same_rows(&queued.files, &report.files) {
                matching = Some(index);
                break;
            }
        }
        if let Some(index) = matching {
            guard.folder_locks[index] = report;
        } else {
            guard.folder_locks.push_back(report);
        }
        drop(guard);
        self.shared.wake.notify_one();
        return false;
    }

    /// Queue one ended unseen walk for the actor to try the whole listing's locks once more.
    pub(crate) fn walk_ended(
        &self,
        unit: String,
    ) {
        let mut guard = self
            .shared
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if !guard.open {
            return;
        }
        guard.reads.push_back(Read::WalkEnded {
            unit,
        });
        self.shared.wake.notify_one();
    }

    /// What:
    ///     `pub(crate) fn set_startable_request(&self, request: StartableRequest)` queues the player's compact
    ///     startable-tracks message and returns without waiting for the actor.
    /// Why:
    ///     The message is fire-and-forget:
    ///     the player names the saved track,
    ///     playing page,
    ///     open page and only visible rows without blocking a frame on the cache actor.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setStartableRequest(request: StartableRequest): void { this.queue.push({ kind: "setStartableTracks", request }); }
    /// ```
    pub(crate) fn set_startable_request(
        &self,
        request: StartableRequest,
    ) {
        // What:     Lock the queue guard, append the message when the queue is open, and wake the actor.
        // Why:      The caller returns after queueing, so no request ever waits on this message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const guard = this.state.lock(); if (!guard.open) return;
        // guard.reads.push({ kind: "setStartableTracks", request }); this.wake.notifyOne();
        // ```
        let mut guard = self
            .shared
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if !guard.open {
            return;
        }
        guard.reads.push_back(Read::SetStartableTracks {
            request,
        });
        self.shared.wake.notify_one();
    }

    /// What:
    ///     `#[cfg(test)] pub(crate) fn hold_actor_for_test(&self) -> mpsc::SyncSender<()>` blocks the actor
    ///     thread inside a test-only read until the test drops the returned sender.
    /// Why:
    ///     The at-once answer test holds the actor busy and proves a table read still returns its gain.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// holdActorForTest(): () => void { /* queue Hold; await started; return release */ }
    /// ```
    /// How many read requests wait in the actor's queue in a test build.
    /// What:
    ///     `queued_reads_for_test` counts the reads queued for the held actor.
    /// Why:
    ///     The walk test waits until its registration or walk end is queued behind the reported folders.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// queuedReadsForTest(): number { return lock(this.state).reads.length; }
    /// ```
    #[cfg(test)]
    pub(crate) fn queued_reads_for_test(&self) -> usize {
        let guard = self
            .shared
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        return guard.reads.len();
    }

    #[cfg(test)]
    pub(crate) fn hold_actor_for_test(&self) -> mpsc::SyncSender<()> {
        // What:     Build the started and release channels the hold read uses to signal and wait.
        // Why:      The test knows the actor entered the hold, and dropping the sender releases it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [startedTx, startedRx] = channel(); const [releaseTx, releaseRx] = channel();
        // ```
        let (started_tx, started_rx) = mpsc::sync_channel(1);
        let (release_tx, release_rx) = mpsc::sync_channel(1);
        // What:     Queue the test-only hold read and wait for its started signal.
        // Why:      Returning only after the actor entered the hold makes the busy condition certain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // guard.reads.push({ kind: "hold", started: startedTx, release: releaseRx }); this.wake.notifyOne();
        // ```
        {
            let mut guard = self
                .shared
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if !guard.open {
                return release_tx;
            }
            guard.reads.push_back(Read::Hold {
                started: started_tx,
                release: release_rx,
            });
            self.shared.wake.notify_one();
        }
        let _ = started_rx.recv();
        return release_tx;
    }
}
