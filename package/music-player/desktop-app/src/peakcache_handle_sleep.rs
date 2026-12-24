//! Putting the private cache to sleep and waking it.
//!
//! What:
//! a sleeping cache is fed no listing,
//! tries no lock,
//! opens no store and asks no keystore.
//! Only its table of gains in memory is kept.
//! Why:
//! while the music folder can be written,
//! the levels stand in that folder and the private cache has nothing to do.

/// Import the handle these methods belong to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CacheHandle } from './peakcache_handle';
/// ```
use super::CacheHandle;
/// What a counting test handle is built from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ForgottenLevels, RetryClock, service } from './peakcache_handle';
/// ```
#[cfg(test)]
use super::{ForgottenLevels, KeystoreAnswer, RetryClock, service};
/// The folder a counting test handle opens its store in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
#[cfg(test)]
use std::path::PathBuf;

/// Sleep and wake,
/// as the controller says them.
impl CacheHandle {
    /// What:
    ///     `sleep` sets the flag every clone of this handle shares.
    /// Why:
    ///     A folder is being opened and may hold its levels itself.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sleep(): void
    /// ```
    pub(crate) fn sleep(&self) {
        self.read_tx.set_asleep(true);
    }

    /// What:
    ///     `wake_up` clears that flag.
    /// Why:
    ///     The open folder cannot hold its levels.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wakeUp(): void
    /// ```
    pub(crate) fn wake_up(&self) {
        self.read_tx.set_asleep(false);
    }

    /// What:
    ///     `is_asleep` reads that flag.
    /// Why:
    ///     Nothing about the keystore is shown to a person while it is set.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isAsleep(): boolean
    /// ```
    pub(crate) fn is_asleep(&self) -> bool {
        return self.read_tx.is_asleep();
    }

    /// What:
    ///     `open_counting` builds a handle over `path` whose keystore opens and counts each question.
    ///     `Arc<AtomicUsize>` is a counter several threads share.
    /// Why:
    ///     A test reads from the counter and from `path` whether a sleeping cache was touched.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static openCounting(path: string, asks: { count: number }): CacheHandle
    /// ```
    #[cfg(test)]
    pub(crate) fn open_counting(
        path: PathBuf,
        asks: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    ) -> CacheHandle {
        return CacheHandle::open_counting_answering(
            path,
            asks,
            KeystoreAnswer::Opened([0xA5_u8; 32]),
            crate::peakcache_events::noop_keystore_notice_sink(),
        );
    }

    /// `open_counting_answering` is `open_counting` whose keystore always gives `answer`
    /// and whose notice events reach `events`.
    #[cfg(test)]
    pub(crate) fn open_counting_answering(
        path: PathBuf,
        asks: std::sync::Arc<std::sync::atomic::AtomicUsize>,
        answer: KeystoreAnswer,
        events: crate::peakcache_events::KeystoreNoticeSink,
    ) -> CacheHandle {
        let clock: RetryClock = RetryClock::production();
        let source = super::super::service::keystore_retry::KeystoreSource::scripted(move || {
            asks.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            return answer;
        });
        let (read_tx, write_tx, gains) = service::spawn_with_keystore_source(
            Some(path),
            false,
            source,
            true,
            clock.clone(),
            events,
            None,
        );
        return CacheHandle {
            read_tx,
            write_tx,
            gains,
            forgotten: ForgottenLevels::default(),
            retry_clock: clock,
        };
    }

    /// What:
    ///     `wait_for_reads` returns once the actor has served everything queued before.
    /// Why:
    ///     A test that says the store was not opened must not look before the actor could have.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waitForReads(): void
    /// ```
    #[cfg(test)]
    pub(crate) fn wait_for_reads(&self) {
        let _ = self.read_stats();
    }
}
