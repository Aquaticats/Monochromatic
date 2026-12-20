//! Request queueing methods on the Android true-peak service handle.

/// Import the bounded reply channel primitives.
use std::sync::mpsc;
/// Import the path buffer passed to the spawned actor thread.
use std::path::PathBuf;
/// Import the shared reference and queue primitives used by the handle.
use std::sync::{
    Arc,
    Condvar,
    Mutex,
};
/// Import the double-ended queue that holds pending reads and mutations.
use std::collections::VecDeque;
/// Import OS thread spawning for the actor.
use std::thread;

/// Import shared encrypted peak-cache types from `truepeak-core`.
use truepeak_core::{
    Decision,
    KeystoreAnswer,
    PrivacyCacheListed,
};

/// Import the registered view payload type.
use crate::service_views::ViewPayload;
/// Import the queue and request types owned by the parent module.
use super::{
    Forget,
    Mutation,
    PageReply,
    QueueState,
    Read,
    SharedQueues,
    TruePeakService,
    Write,
};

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

    /// Look up a page's cached decisions and report whether the page fit one read.
    pub(crate) fn get_page_reply(
        &self,
        unit: String,
        listed: Vec<PrivacyCacheListed>,
        screen: Option<(usize, usize)>,
    ) -> PageReply {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        {
            let mut guard = self
                .shared
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if !guard.open {
                return PageReply {
                    decisions: Vec::new(),
                    whole_page: false,
                };
            }
            let count = listed.len();
            guard.reads.push_back(Read::GetPage {
                unit,
                listed,
                screen,
                reply: reply_tx,
            });
            self.shared.wake.notify_one();
            drop(guard);
            return match reply_rx.recv() {
                Ok(found) => found,
                Err(_) => PageReply {
                    decisions: vec![None; count],
                    whole_page: false,
                },
            };
        }
    }

    /// Queue a read-ahead window lookup and wait for its answer.
    pub(crate) fn get_page_ahead(
        &self,
        unit: String,
        listed: Vec<PrivacyCacheListed>,
        screen: Option<(usize, usize)>,
    ) -> PageReply {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        {
            let mut guard = self
                .shared
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if !guard.open {
                return PageReply {
                    decisions: Vec::new(),
                    whole_page: false,
                };
            }
            guard.reads.push_back(Read::PageAhead {
                unit,
                listed,
                screen,
                reply: reply_tx,
            });
            self.shared.wake.notify_one();
            drop(guard);
            return match reply_rx.recv() {
                Ok(answer) => answer,
                Err(_) => PageReply {
                    decisions: Vec::new(),
                    whole_page: false,
                },
            };
        }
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
