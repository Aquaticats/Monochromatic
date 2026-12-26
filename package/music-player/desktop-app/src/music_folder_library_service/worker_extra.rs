//! Worker request handling moved out of the main worker file.

/// Import the worker type the methods extend.
use super::worker_operations::Worker;
/// Import the worker names.
use super::*;
/// Methods of `Worker` for changes,
/// measured batches and carry-over.
impl Worker {
    /// Apply watcher-reported changes and answer with the look report.
    pub(crate) fn handle_changes(
        &mut self,
        changed: Vec<ObservedFile>,
        removed: Vec<Vec<u8>>,
        day: u32,
    ) {
        let cache_changed: Vec<ObservedFile> = self.observed_for_cache(&changed);
        let mut cache_removed: Vec<Vec<u8>> = Vec::with_capacity(removed.len());
        for path in removed {
            cache_removed.push(self.to_cache_path(path));
        }
        let report = self
            .library
            .apply_changes(&cache_changed, &cache_removed, day);
        self.note_report(&report);
        let changes = self.drain_changes();
        let _ = self.events.send(MusicFolderEvent::LookApplied(
            Ok(self.opened_report(report)),
            changes,
        ));
    }

    /// Record many measured levels and answer once.
    pub(crate) fn handle_record_measurements(
        &mut self,
        files: Vec<(ObservedFile, Decision)>,
    ) {
        for (file, decision) in files {
            let observed = self.observe_for_cache(&file);
            let _ = self.library.record_measurement(&observed, decision, None);
            self.touched.insert(observed.path);
        }
        let _ = self.events.send(MusicFolderEvent::Measured(Ok(None)));
        self.write_if_due();
    }

    /// Writes the measured levels when the wait since the last write has passed,
    /// so a player that is killed keeps them.
    /// It runs here,
    /// on the worker,
    /// so measuring and clicks go on while a drive is silent,
    /// and the wait starts when the write ends,
    /// so no second write queues behind it.
    pub(crate) fn write_if_due(&mut self) {
        // `if let Some(x)` runs the block only when a write was made.
        if let Some(shared_result) = self.library.flush_facts_if_due() {
            let result = self.facts_result(shared_result);
            let changes = self.drain_changes();
            let _ = self.events.send(MusicFolderEvent::Flushed {
                result,
                changes,
            });
        }
    }
}
