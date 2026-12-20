//! Test-only movement of the cache handle's manual retry clock.
//!
//! What:
//! `advance_keystore_retry_clock` sets the manual clock and waits for the actor to poll its retry schedule.
//! Why:
//! retry tests give time to the code explicitly instead of sleeping.

/// Import the bounded one-shot reply channel.
use std::sync::mpsc;

/// Test-only retry clock movement over the cache handle.
impl super::CacheHandle {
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
