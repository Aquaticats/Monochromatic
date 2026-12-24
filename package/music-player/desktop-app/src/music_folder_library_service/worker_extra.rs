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

    /// Record the levels kept on this computer for the files a look found,
    /// below the opened folder,
    /// with the size and time they were measured at.
    /// The next write of the folder puts them there.
    /// Only a `whole` look lets the kept files go afterwards,
    /// since a part of the folder that could not be read may hold the rest.
    pub(crate) fn record_kept_levels(&mut self, observed: &[ObservedFile], whole: bool) {
        let Some((folder, identity)) = self.kept_levels.take() else {
            return;
        };
        let (kept, levels) = super::levels_not_yet_in_the_folder::gather_kept(&folder, identity);
        // A table from the hash of a path to what was kept under it.
        let mut by_hash: std::collections::HashMap<Vec<u8>, (ObservedFile, Decision)> =
            std::collections::HashMap::with_capacity(levels.len());
        for (hashed, decision) in levels {
            by_hash.insert(hashed.path.clone(), (hashed, decision));
        }
        for file in observed {
            if by_hash.is_empty() {
                break;
            }
            let hash: Vec<u8> = crate::session::hash_of_a_track(&file.path).into_bytes();
            let Some((hashed, decision)) = by_hash.remove(&hash) else {
                continue;
            };
            if hashed.size != file.size || hashed.time_nanos != file.time_nanos {
                continue;
            }
            let found = self.observe_for_cache(file);
            let _ = self.library.record_measurement(&found, decision, None);
            self.touched.insert(found.path);
        }
        if whole {
            self.owed.extend(kept);
        } else {
            self.kept_levels = Some((folder, identity));
        }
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
