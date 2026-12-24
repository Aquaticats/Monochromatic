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
}
