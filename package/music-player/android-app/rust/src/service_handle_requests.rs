//! View,
//! track,
//! selection and flush request queueing on the Android true-peak service handle.
//!
//! What:
//! These methods extend `TruePeakService` with the replies that queue a view registration,
//! a view finish,
//! a track lookup or write,
//! a forgotten tombstone,
//! a selection seal or open,
//! an unlock wait,
//! and a flush.
//! Why:
//! The request queueing path shares the handle's shared queue and reply channels,
//! and moving it out of `service_handle.rs` keeps that file under its line budget.

/// Import the bounded reply channel primitives.
/// What:
///     `mpsc::sync_channel` builds a bounded one-slot reply channel for each request.
/// Why:
///     Most requests wait for one answer while writes can be fire-and-forget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a one-item queue with a promise answer.
/// ```
use std::sync::mpsc;

/// Import shared encrypted peak-cache types.
/// What:
///     `Decision` is one stored gain decision;
///     `PrivacyCacheListed` is one listed audio file's metadata.
/// Why:
///     Track requests carry a row and return or store a measured decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Decision, PrivacyCacheListed } from 'truepeak-core';
/// ```
use truepeak_core::{
    Decision,
    PrivacyCacheListed,
};

/// Import the registered view payload type.
/// What:
///     `ViewPayload` is the registration message carrying a unit's listed rows and opener state.
/// Why:
///     View registration queues this payload to the actor and waits for its unlock answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ViewPayload } from './service_views.ts';
/// ```
use crate::service_views::ViewPayload;

/// Import the queue and request types owned by the parent module.
/// What:
///     `Read` and `Mutation` are the actor request variants;
///     `Write` and `Forget` are mutation payloads;
///     `SelectedOpenState` is the selected-open reply;
///     `TruePeakService` is the handle this module extends.
/// Why:
///     These methods push requests carrying those types onto the shared queues.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Read, Mutation, Write, Forget, SelectedOpenState, TruePeakService } from './service.ts';
/// ```
use super::{
    Forget,
    Mutation,
    Read,
    SelectedOpenState,
    TruePeakService,
    Write,
};

/// Track,
/// view,
/// selection and flush request queueing on the service handle.
impl TruePeakService {
    /// Queue levels read from the music folder facts file and return at once.
    pub(crate) fn record_music_folder_levels(
        &self,
        levels: Vec<crate::service_actor_music_folder::MusicFolderLevel>,
    ) {
        let mut guard = self
            .shared
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if !guard.open {
            return;
        }
        guard.reads.push_back(Read::MusicFolderLevels {
            levels,
        });
        self.shared.wake.notify_one();
    }

    /// Queue removal of music-folder levels the look found changed and return at once.
    pub(crate) fn forget_music_folder_levels(
        &self,
        uris: Vec<String>,
    ) {
        let mut guard = self
            .shared
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if !guard.open {
            return;
        }
        guard.reads.push_back(Read::MusicFolderForgotten {
            uris,
        });
        self.shared.wake.notify_one();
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
