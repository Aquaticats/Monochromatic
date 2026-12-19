//! The native encrypted true-peak cache service handle for Android.
//!
//! Kotlin holds one opaque `jlong` handle to a `TruePeakService`.
//! The handle queues reads and mutations for the actor thread that owns the
//! `truepeak_core::PrivacyCacheLibrary` under `filesDir/peak-cache/`.
//! The actor state lives in `service_actor.rs`,
//!  and its event loop lives in `service_run.rs`.
//! Reads drain ahead of writes,
//!  with a dirty read-your-writes overlay and debounced saves
//!  (~2 seconds after the last write,
//!  at most 10 seconds after the first unsaved write,
//!  when unsaved bytes cross the threshold,
//!  on explicit `Flush`,
//!  and on shutdown).
//! On open,
//!  legacy plain `decisions.db*` and `track-durations*.tsv*` files are deleted
//!  ("delete and re-measure").

/// Import the double-ended queue that holds pending reads and mutations.
use std::collections::VecDeque;
/// Import the path buffer passed to the spawned actor thread.
use std::path::PathBuf;
/// Import bounded reply channel primitives.
use std::sync::mpsc::{
    self,
    SyncSender,
};
/// Import synchronization primitives shared between the handle and actor thread.
use std::sync::{
    Arc,
    Condvar,
    Mutex,
};
/// Import OS thread spawning.
use std::thread;

/// Import JNI 64-bit pointer handle type.
use jni::sys::jlong;

/// Import shared encrypted peak-cache types from `truepeak-core`.
use truepeak_core::{
    Decision,
    KeystoreAnswer,
    PrivacyCacheListed,
};

/// Read requests served ahead of queued mutations.
pub(crate) enum Read {
    /// Look up one track's cached decision.
    Get {
        /// Track metadata that forms the cache lookup key.
        listed: PrivacyCacheListed,
        /// One-slot reply channel for the cached decision.
        reply: SyncSender<Option<Decision>>,
    },
    /// Seal the selected track's plaintext under the working secret.
    SealSelected {
        /// Selected-track bytes to seal.
        plaintext: Vec<u8>,
        /// One-slot reply channel for the sealed bytes.
        reply: SyncSender<Option<Vec<u8>>>,
    },
    /// Open the selected track's sealed bytes under any unlocked secret.
    OpenSelected {
        /// Sealed selected-track bytes to open.
        sealed: Vec<u8>,
        /// One-slot reply channel for the plaintext bytes.
        reply: SyncSender<Option<Vec<u8>>>,
    },
    /// Take the secret that unlock asked Kotlin to reseal.
    TakeReseal {
        /// One-slot reply channel for the pending secret.
        reply: SyncSender<Option<[u8; 32]>>,
    },
    /// Drain queued mutations and save all unsaved records to disk.
    Flush {
        /// One-slot reply channel signalled after the flush completes.
        reply: SyncSender<()>,
    },
}

/// One write storing a resolved decision and its content ID.
pub(crate) struct Write {
    /// Track metadata that forms the cache lookup key.
    pub(crate) listed: PrivacyCacheListed,
    /// The track's 128-bit content ID used for measurement versioning.
    pub(crate) content_id: u128,
    /// The resolved decision to store.
    pub(crate) decision: Decision,
    /// Optional reply channel signalled after the write is applied.
    pub(crate) applied: Option<SyncSender<()>>,
}

/// One removal writing a `Forgotten` tombstone for a track.
pub(crate) struct Forget {
    /// Track metadata that forms the cache lookup key.
    pub(crate) listed: PrivacyCacheListed,
    /// The track's 128-bit content ID used for measurement versioning.
    pub(crate) content_id: u128,
    /// One-slot reply channel for whether the tombstone was applied.
    pub(crate) reply: SyncSender<bool>,
}

/// Queued cache mutation variants.
pub(crate) enum Mutation {
    /// Queue a decision write for the actor thread.
    Write(
        /// Decision write payload.
        Write,
    ),
    /// Queue a `Forgotten` tombstone for the actor thread.
    Forget(
        /// Tombstone payload.
        Forget,
    ),
}

/// Shared read and mutation queues guarded by one mutex.
pub(crate) struct QueueState {
    /// Reads served ahead of queued mutations.
    pub(crate) reads: VecDeque<Read>,
    /// Mutations waiting for the actor thread.
    pub(crate) writes: VecDeque<Mutation>,
    /// Whether the handle still accepts new work.
    pub(crate) open: bool,
}

/// Lock-and-condvar pair shared between the actor thread and handle.
pub(crate) struct SharedQueues {
    /// Guarded queue state.
    pub(crate) state: Mutex<QueueState>,
    /// Wakeup signal for the actor thread.
    pub(crate) wake: Condvar,
}

/// Handle Kotlin holds as a `jlong` (`Arc<SharedQueues>` is `Send + Sync`).
pub struct TruePeakService {
    /// Queues shared with the actor thread.
    shared: Arc<SharedQueues>,
}

/// Stop accepting work when the handle is dropped.
impl Drop for TruePeakService {
    /// Mark the queue closed and wake the actor so it flushes and exits.
    fn drop(&mut self) {
        let mut guard = self
            .shared
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.open = false;
        self.shared.wake.notify_one();
    }
}

/// Queue reads and mutations for the actor thread.
impl TruePeakService {
    /// Spawn the actor thread for `cache_root` with the normalized keystore answer from Kotlin.
    pub(crate) fn open(
        cache_root: String,
        keystore: KeystoreAnswer,
    ) -> TruePeakService {
        let shared = Arc::new(SharedQueues {
            state: Mutex::new(QueueState {
                reads: VecDeque::new(),
                writes: VecDeque::new(),
                open: true,
            }),
            wake: Condvar::new(),
        });
        let worker_shared = Arc::clone(&shared);
        thread::spawn(move || {
            crate::service_run::run(PathBuf::from(cache_root), keystore, worker_shared);
        });
        return TruePeakService {
            shared,
        };
    }

    /// Look up one track's cached decision without decoding.
    pub(crate) fn get(
        &self,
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

    /// Open sealed selected-track bytes under any unlocked generation's secret.
    pub(crate) fn open_selected(
        &self,
        sealed: Vec<u8>,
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
            guard.reads.push_back(Read::OpenSelected {
                sealed,
                reply: reply_tx,
            });
            self.shared.wake.notify_one();
        }
        return reply_rx.recv().ok().flatten();
    }

    /// Fetch once any secret that `PrivacyCacheLibrary::unlock` asked Kotlin to seal.
    pub(crate) fn take_reseal(&self) -> Option<[u8; 32]> {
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
            guard.reads.push_back(Read::TakeReseal {
                reply: reply_tx,
            });
            self.shared.wake.notify_one();
        }
        return reply_rx.recv().ok().flatten();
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

/// Rebuild a shared reference from the opaque handle,
///  or `None` for the `0` sentinel.
pub(crate) fn service_ref<'a>(handle: jlong) -> Option<&'a TruePeakService> {
    if handle == 0 {
        return None;
    }
    return Some(unsafe { &*(handle as *const TruePeakService) });
}
