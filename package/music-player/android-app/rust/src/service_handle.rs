//! Request queueing methods on the Android true-peak service handle.

/// Import the bounded reply channel primitives.
use std::sync::mpsc;
/// Import the path buffer passed to the spawned actor thread.
use std::path::PathBuf;
/// Import the shared queue owner both the handle and actor thread keep.
use std::sync::Arc;
/// Import OS thread spawning for the actor.
use std::thread;

/// Import shared encrypted peak-cache types and the gain table from `truepeak-core`.
use truepeak_core::{
    Decision,
    GainsOfTracksHeldInMemory,
    KeystoreAnswer,
    PrivacyCacheListed,
};
/// Import the whole-MB to byte budget conversion shared with the actor's limit message.
use crate::service_memory_limit::memory_limit_budget;

/// Import the registered view payload type.
use crate::service_views::ViewPayload;
/// Import the quiet keystore source the actor asks on worker threads.
use crate::service_keystore::KeystoreSource;
/// Import the queue and request types owned by the parent module.
use super::{
    FolderLockReport,
    Forget,
    Mutation,
    Read,
    SelectedOpenState,
    SharedQueues,
    StartableRequest,
    TruePeakService,
    Write,
};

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

/// Queue reads and mutations for the actor thread.
impl TruePeakService {
    /// Spawn the actor thread for `cache_root` with one already answered keystore result.
    pub(crate) fn open(
        cache_root: String,
        keystore: KeystoreAnswer,
    ) -> TruePeakService {
        return Self::spawn(cache_root, keystore, true, KeystoreSource::constant(keystore), None);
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
        if let Some(existing) = guard
            .folder_locks
            .iter_mut()
            .find(|queued| return queued.folder == report.folder && same_rows(&queued.files, &report.files))
        {
            *existing = report;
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
    ///     open page and only visible rows
    ///     without blocking a frame on the cache actor.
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

    /// Register one view and attempt unlock with its locks through its descriptor opener.
    pub(crate) fn register_view(
        &self,
        payload: ViewPayload,
    ) -> bool {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        {
            let mut guard = self
                .shared
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if !guard.open {
                return false;
            }
            guard.reads.push_back(Read::RegisterView {
                payload,
                reply: reply_tx,
            });
            self.shared.wake.notify_one();
        }
        return reply_rx.recv().unwrap_or(false);
    }

    /// Append locks for one view after its lookups and return how many records were written.
    pub(crate) fn finish_view(
        &self,
        unit: String,
    ) -> u64 {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        {
            let mut guard = self
                .shared
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if !guard.open {
                return 0;
            }
            guard.writes.push_back(Mutation::FinishView {
                unit,
                reply: reply_tx,
            });
            self.shared.wake.notify_one();
        }
        return reply_rx.recv().unwrap_or(0);
    }

    /// Look up one track's cached decision without decoding.
    pub(crate) fn get(
        &self,
        unit: String,
        listed: PrivacyCacheListed,
    ) -> Option<Decision> {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        {
            let mut guard = self
                .shared
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if !guard.open {
                return None;
            }
            guard.reads.push_back(Read::Get {
                unit,
                listed,
                reply: reply_tx,
            });
            self.shared.wake.notify_one();
        }
        return reply_rx.recv().ok().flatten();
    }

    /// Queue a decision write (fire-and-forget when `wait` is false).
    pub(crate) fn put(
        &self,
        unit: String,
        listed: PrivacyCacheListed,
        content_id: u128,
        decision: Decision,
        wait: bool,
    ) {
        let (applied_tx, applied_rx) = if wait {
            let (tx, rx) = mpsc::sync_channel(1);
            (Some(tx), Some(rx))
        } else {
            (None, None)
        };
        {
            let mut guard = self
                .shared
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if !guard.open {
                return;
            }
            guard.writes.push_back(Mutation::Write(Write {
                unit,
                listed,
                content_id,
                decision,
                applied: applied_tx,
            }));
            self.shared.wake.notify_one();
        }
        if let Some(rx) = applied_rx {
            let _ = rx.recv();
        }
    }

    /// Write a `Forgotten` tombstone for a track so the next resolve re-measures it.
    pub(crate) fn forget(
        &self,
        unit: String,
        listed: PrivacyCacheListed,
        content_id: u128,
    ) -> bool {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        {
            let mut guard = self
                .shared
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if !guard.open {
                return false;
            }
            guard.writes.push_back(Mutation::Forget(Forget {
                unit,
                listed,
                content_id,
                reply: reply_tx,
            }));
            self.shared.wake.notify_one();
        }
        return reply_rx.recv().unwrap_or(false);
    }

    /// Seal selected-track bytes under the working generation's secret.
    pub(crate) fn seal_selected(
        &self,
        plaintext: Vec<u8>,
    ) -> Option<Vec<u8>> {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        {
            let mut guard = self
                .shared
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if !guard.open {
                return None;
            }
            guard.reads.push_back(Read::SealSelected {
                plaintext,
                reply: reply_tx,
            });
            self.shared.wake.notify_one();
        }
        return reply_rx.recv().ok().flatten();
    }

    /// Open sealed selected-track bytes,
    /// waiting for the cache to unlock or the keystore to settle when `wait_for_unlock` is true.
    pub(crate) fn open_selected(
        &self,
        sealed: Vec<u8>,
        wait_for_unlock: bool,
    ) -> SelectedOpenState {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        {
            let mut guard = self
                .shared
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if !guard.open {
                return SelectedOpenState::Locked;
            }
            guard.reads.push_back(Read::OpenSelected {
                sealed,
                wait_for_unlock,
                reply: reply_tx,
            });
            self.shared.wake.notify_one();
        }
        return reply_rx
            .recv()
            .unwrap_or(SelectedOpenState::Locked);
    }

    /// Block the calling worker until the cache unlocks or the keystore settles locked.
    pub(crate) fn await_unlocked(&self) -> bool {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        {
            let mut guard = self
                .shared
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if !guard.open {
                return false;
            }
            guard.reads.push_back(Read::AwaitUnlocked {
                reply: reply_tx,
            });
            self.shared.wake.notify_one();
        }
        return reply_rx.recv().unwrap_or(false);
    }

    /// Drain queued mutations and flush all unsaved records to disk.
    pub(crate) fn flush(&self) {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        {
            let mut guard = self
                .shared
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if !guard.open {
                return;
            }
            guard.reads.push_back(Read::Flush {
                reply: reply_tx,
            });
            self.shared.wake.notify_one();
        }
        let _ = reply_rx.recv();
    }
}
