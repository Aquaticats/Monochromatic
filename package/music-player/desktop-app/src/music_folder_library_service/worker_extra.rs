//! Worker request handling moved out of the main worker file.

/// Import the worker names.
use super::*;
/// Import the worker type the methods extend.
use super::worker_operations::Worker;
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
        let report = self.library.apply_changes(&cache_changed, &cache_removed, day);
        self.note_report(&report);
        let changes = self.drain_changes();
        let _ = self.events.send(MusicFolderEvent::LookApplied(
            Ok(self.opened_report(report)),
            changes,
        ));
    }

    /// Record the levels kept on this computer for this folder,
    /// and say whether there were any.
    /// The next write of the folder puts them there.
    pub(crate) fn take_in_kept_levels(&mut self, folder: &std::path::Path, identity: CacheIdentity) -> bool {
        let (kept, levels) = super::levels_not_yet_in_the_folder::gather_kept(folder, identity);
        self.owed = kept;
        let any: bool = !levels.is_empty();
        for (file, decision) in levels {
            let observed = self.observe_for_cache(&file);
            let _ = self.library.record_measurement(&observed, decision, None);
            self.touched.insert(observed.path);
        }
        return any;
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
    }


}
