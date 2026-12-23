//! Private-cache handle queries added for the music-folder facts.

/// Import the parent handle module's names.
use super::*;

/// Methods of `CacheHandle` that read the open state and many decisions at once.
impl CacheHandle {
    /// Say whether a secret opened the private cache.
    pub(crate) fn is_unlocked(&self) -> bool {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        if !self.read_tx.send(Read::IsUnlocked {
            reply: reply_tx,
        }) {
            return false;
        }
        return reply_rx.recv().unwrap_or(false);
    }

    /// Read one cached decision per path in one look.
    pub(crate) fn decisions_for_paths(
        &self,
        paths: &[PathBuf],
    ) -> Vec<Option<Decision>> {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        if !self.read_tx.send(Read::Decisions {
            paths: paths.to_vec(),
            reply: reply_tx,
        }) {
            return Vec::new();
        }
        return reply_rx.recv().unwrap_or_default();
    }
}
