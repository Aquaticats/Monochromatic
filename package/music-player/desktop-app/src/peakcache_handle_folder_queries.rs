//! Private-cache handle helpers added for the music-folder facts.

/// Import the parent handle module's names.
use super::*;

/// Methods of `CacheHandle` that the music-folder facts use.
impl CacheHandle {
    /// Test-only count of decision writes queued through this handle.
    #[cfg(test)]
    pub(crate) fn upsert_calls(&self) -> usize {
        return self.upserts.load(std::sync::atomic::Ordering::Relaxed);
    }
}
