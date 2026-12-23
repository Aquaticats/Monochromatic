//! Test-only retry clock and scripted keystore constructors for the cache handle.
//!
//! What:
//! `open_at_with_keystore_source` builds a test actor with a scripted quiet keystore and manual clock,
//! and `advance_keystore_retry_clock` sets that clock and waits for the actor to poll its retry schedule.
//! Why:
//! retry tests give time to the code explicitly instead of sleeping and never ask the host keyring.

/// Import the bounded one-shot reply channel.
use std::sync::mpsc;
/// Import the owned path type for the test cache folder.
use std::path::PathBuf;
/// Import the quiet keystore source and retry clock types used by the test constructor.
use super::super::service::keystore_retry::{
    KeystoreSource,
    RetryClock,
};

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
            false,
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
            #[cfg(test)]
            upserts: std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            retry_clock: clock,
        };
    }

    /// Move a test retry clock to `elapsed` and wait until the actor polled its retry schedule.
    /// Why:
    ///     retry tests give time to the code explicitly instead of sleeping.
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
