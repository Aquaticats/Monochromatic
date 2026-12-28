//! Test-only retry clock and scripted keystore constructors for the cache handle.
//!
//! What:
//! `open_at_with_keystore_source` builds a test actor with a scripted quiet keystore and manual clock,
//! and `advance_keystore_retry_clock` sets that clock and waits for the actor to poll its retry schedule.
//! Why:
//! retry tests give time to the code explicitly instead of sleeping and never ask the host keyring.

/// Import the quiet keystore source and retry clock types used by the test constructor.
use super::super::service::keystore_retry::{
    KeystoreSource,
    RetryClock,
};
/// Import the owned path type for the test cache folder.
use std::path::PathBuf;
/// Import the bounded one-shot reply channel.
use std::sync::mpsc;

/// Test-only retry clock movement and scripted keystore setup over the cache handle.
impl super::CacheHandle {
    /// Start a test actor with a scripted quiet keystore source and a manual retry clock.
    /// What:
    ///     `open_at_with_keystore_source` opens a throwaway cache folder,
    ///     answers every quiet keystore call from `source`,
    ///     and drives retry time from `clock`.
    /// Why:
    ///     retry tests script successive answers and move the clock instead of asking the host keyring or sleeping.
    ///
    pub(crate) fn open_at_with_keystore_source(
        path: PathBuf,
        source: KeystoreSource,
        clock: RetryClock,
        events: crate::peakcache_events::KeystoreNoticeSink,
    ) -> super::CacheHandle {
        let (read_tx, write_tx, gains) = super::super::service::spawn_with_keystore_source(
            Some(path),
            source,
            true,
            clock.clone(),
            events,
            None,
        );
        return super::CacheHandle {
            read_tx,
            write_tx,
            gains,
            forgotten: Default::default(),
            #[cfg(test)]
            retry_clock: clock,
            #[cfg(test)]
            listing_log: std::sync::Arc::default(),
        };
    }

    /// Move a test retry clock to `elapsed` and wait until the actor polled its retry schedule.
    /// Why:
    ///     retry tests give time to the code explicitly instead of sleeping.
    /// Start a test actor whose keyring never answers until the returned sender is used or dropped.
    pub(crate) fn open_at_with_silent_keyring(
        path: PathBuf
    ) -> (super::CacheHandle, mpsc::Sender<()>) {
        let (answer, waiting) = mpsc::channel::<()>();
        let silent = std::sync::Mutex::new(waiting);
        let source: KeystoreSource = KeystoreSource::scripted(move || {
            // The sender's drop answers too, so a failed test leaves no thread waiting.
            let _ = crate::mutex_poison_recovery::lock_recovering_from_poison(&silent).recv();
            return truepeak_core::KeystoreAnswer::Unreachable;
        });
        let cache = super::CacheHandle::open_at_with_keystore_source(
            path,
            source,
            RetryClock::production(),
            crate::peakcache_events::noop_keystore_notice_sink(),
        );
        return (cache, answer);
    }

    pub(crate) fn advance_keystore_retry_clock(
        &self,
        elapsed: std::time::Duration,
    ) {
        self.retry_clock.set_manual(elapsed);
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        if self.read_tx.send(super::Read::KeystoreRetryTick {
            reply: reply_tx,
        }) {
            let _ = reply_rx.recv();
        }
    }
}
