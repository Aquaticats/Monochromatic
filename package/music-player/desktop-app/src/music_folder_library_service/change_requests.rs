//! Requests that send watcher changes,
//! measured batches and carry-over asks to the worker.

/// Import the request shapes and service names.
use super::*;

/// Methods of the desktop library handle for change and measurement batches.
impl MusicFolderLibrary {
    /// Apply watcher-reported files added,
    /// changed and removed to the facts.
    pub fn apply_changes(
        &self,
        changed: Vec<ObservedFile>,
        removed: Vec<Vec<u8>>,
        day: u32,
    ) -> io::Result<()> {
        return self.send(Request::Changes {
            changed,
            removed,
            day,
        });
    }

    /// Record many measured levels on the worker without a write.
    pub fn record_measurements(
        &self,
        files: Vec<(ObservedFile, Decision)>,
    ) -> io::Result<()> {
        return self.send(Request::RecordMeasurements {
            files,
        });
    }

    /// Ask the worker to take private-cache levels of these files over and flush once.
    pub(crate) fn carry_over_from_private(
        &self,
        files: Vec<ObservedFile>,
        cache: crate::peakcache::CacheHandle,
    ) -> io::Result<()> {
        return self.send(Request::CarryOver {
            files,
            cache,
        });
    }
}
