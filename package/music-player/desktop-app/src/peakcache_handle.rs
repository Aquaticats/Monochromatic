//! Synchronous cloneable handle to the encrypted peak-cache actor.

/// Import `HashSet` returned by `known_paths`.
use std::collections::HashSet;
/// Import path types for track lookups and test directories.
use std::path::{
    Path,
    PathBuf,
};
/// Import bounded one-shot reply channels.
use std::sync::mpsc;

/// Import the shared `Decision` value type.
use truepeak_core::Decision;
/// Import the keystore answer type used by the restore test constructor.
#[cfg(test)]
use truepeak_core::KeystoreAnswer;

/// Import the sibling actor module.
use super::service::{
    self,
    Read,
    ReadSender,
    Upsert,
    Write,
    WriteSender,
};

/// Shareable handle holding only channel senders to the peak-cache actor thread.
#[derive(Clone)]
pub(crate) struct CacheHandle {
    /// Sender for read requests served ahead of the writes.
    read_tx: ReadSender,
    /// Sender for write requests queued behind the reads.
    write_tx: WriteSender,
}

/// Synchronous cache operations forwarding to the actor thread.
impl CacheHandle {
    /// Start the production actor and report its keystore notice events through `events`.
    /// What:
    ///     `open_with_events` is production `open` with the callback the actor calls on keystore facts.
    /// Why:
    ///     the window needs those facts to decide its keystore notices,
    ///     and tests keep using `open` with a sink that drops them.
    ///
    pub(crate) fn open_with_events(
        events: crate::peakcache_events::KeystoreNoticeSink,
    ) -> CacheHandle {
        let (read_tx, write_tx) = service::spawn_with_events(super::cache_root(), true, None, events);
        return CacheHandle {
            read_tx,
            write_tx,
        };
    }

    /// Start the actor on a throwaway test folder without touching real config files or keyring.
    #[cfg(test)]
    pub(crate) fn open_at(path: PathBuf) -> CacheHandle {
        let (read_tx, write_tx) = service::spawn(Some(path), false, Some([0xA5_u8; 32]));
        return CacheHandle {
            read_tx,
            write_tx,
        };
    }

    /// Start a test actor with a chosen keystore answer and notice-event callback.
    /// What:
    ///     `open_at_with_answer` opens a throwaway cache folder with `answer` used instead of the OS keystore,
    ///     and sends every keystore notice event to `events`.
    /// Why:
    ///     restore tests need deterministic NeedsYou and Opened answers and must read the same notice events the window reads.
    ///
    #[cfg(test)]
    pub(crate) fn open_at_with_answer(
        path: PathBuf,
        answer: KeystoreAnswer,
        events: crate::peakcache_events::KeystoreNoticeSink,
    ) -> CacheHandle {
        let (read_tx, write_tx) = service::spawn_with_events(Some(path), false, Some(answer), events);
        return CacheHandle {
            read_tx,
            write_tx,
        };
    }

    /// Start a no-op degraded handle for tests that never exercise persistence.
    #[cfg(test)]
    pub(crate) fn open_degraded() -> CacheHandle {
        let (read_tx, write_tx) = service::spawn(None, false, None);
        return CacheHandle {
            read_tx,
            write_tx,
        };
    }

    /// Look up one track's cached decision by path.
    pub(crate) fn get_path(
        &self,
        path: &Path,
    ) -> Option<Decision> {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        if !self.read_tx.send(Read::GetPath {
            path: path.to_path_buf(),
            reply: reply_tx,
        }) {
            return None;
        }
        return reply_rx.recv().ok().flatten();
    }

    /// Queue a fire-and-forget decision write for `path`.
    pub(crate) fn upsert_path(
        &self,
        path: &Path,
        decision: Decision,
    ) {
        let _ = self.write_tx.send(Write::PutPath(Upsert {
            path: path.to_path_buf(),
            decision,
        }));
    }

    /// Return the subset of `paths` that already carry an exact cached decision.
    pub(crate) fn known_paths(
        &self,
        paths: &[PathBuf],
    ) -> HashSet<PathBuf> {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        if !self.read_tx.send(Read::KnownPaths {
            paths: paths.to_vec(),
            reply: reply_tx,
        }) {
            return HashSet::new();
        }
        return reply_rx.recv().unwrap_or_default();
    }

    /// Queue a whole-unit lock rebuild after a folder scan or sweep finishes.
    pub(crate) fn relock_unit(
        &self,
        paths: &[PathBuf],
    ) {
        if paths.is_empty() {
            return;
        }
        let _ = self.write_tx.send(Write::RelockUnit {
            paths: paths.to_vec(),
        });
    }

    /// Try to unlock the cache from the OS keystore alone.
    /// False leaves time and Opus locks for later.
    pub(crate) fn unlock_keystore(&self) -> bool {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        if !self.read_tx.send(Read::UnlockKeystore { reply: reply_tx }) {
            return false;
        }
        return reply_rx.recv().unwrap_or(false);
    }

    /// Seal a selected track path as lowercase hex using the unlocked working generation secret.
    pub(crate) fn seal_selected(
        &self,
        path: &Path,
    ) -> Option<String> {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        let plaintext = path.to_string_lossy().into_owned().into_bytes();
        if !self.read_tx.send(Read::SealSelected {
            plaintext,
            reply: reply_tx,
        }) {
            return None;
        }
        let bytes = reply_rx.recv().ok().flatten()?;
        return Some(super::encode_hex(&bytes));
    }

    /// Open a hex-encoded sealed selected track path using any unlocked generation secret.
    pub(crate) fn open_selected(
        &self,
        sealed_hex: &str,
    ) -> Option<PathBuf> {
        let sealed = super::decode_hex(sealed_hex)?;
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        if !self.read_tx.send(Read::OpenSelected {
            sealed,
            reply: reply_tx,
        }) {
            return None;
        }
        let plain = reply_rx.recv().ok().flatten()?;
        let text = String::from_utf8(plain).ok()?;
        return Some(PathBuf::from(text));
    }

    /// Compute a keyed opaque 16-byte reference for a file's content.
    #[allow(dead_code)]
    pub(crate) fn opaque_ref(
        &self,
        path: &Path,
    ) -> Option<[u8; 16]> {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        if !self.read_tx.send(Read::OpaqueRef {
            path: path.to_path_buf(),
            reply: reply_tx,
        }) {
            return None;
        }
        return reply_rx.recv().ok().flatten();
    }

    /// Try the keystore again after the system unlock prompt finished.
    pub(crate) fn retry_unlock(&self) {
        let _ = self.read_tx.send(Read::RetryUnlock);
    }

    /// Flush all queued and unsaved writes to disk before returning.
    #[cfg(test)]
    pub(crate) fn flush(&self) {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        if self.read_tx.send(Read::Flush {
            reply: reply_tx,
        }) {
            let _ = reply_rx.recv();
        }
    }
}
