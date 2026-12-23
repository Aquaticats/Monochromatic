//! Worker request handling moved out of the main worker file.

/// Import the worker names.
use super::*;
/// Import the worker type the methods extend.
use super::worker_operations::Worker;
/// Import the shared measurement shape.
use truepeak_core::music_folder_library::{
    self as shared,
    Measurement,
};

/// Methods of `Worker` for changes,
/// measured batches and carry-over.
impl Worker {
    /// Keep only the measurements whose path the facts have no level for.
    pub(crate) fn missing_from_facts(
        &self,
        levels: Vec<Measurement>,
    ) -> Vec<Measurement> {
        let mut known: std::collections::HashSet<Vec<u8>> = std::collections::HashSet::new();
        for (path, _level) in self.library.levels() {
            known.insert(path);
        }
        let mut missing: Vec<Measurement> = Vec::new();
        for level in levels {
            let file: ObservedFile = self.observe_for_cache(&level.file);
            if known.contains(&file.path) {
                continue;
            }
            missing.push(Measurement {
                file,
                decision: level.decision,
                content_id: level.content_id,
            });
        }
        return missing;
    }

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
        let _ = self.events.send(MusicFolderEvent::LookApplied(
            Ok(self.opened_report(report)),
            self.current_levels(),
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
        }
        let _ = self.events.send(MusicFolderEvent::Measured(Ok(None)));
    }

    /// Carry private-cache levels over for the observed files and flush once.
    pub(crate) fn handle_carry_over(
        &mut self,
        files: Vec<ObservedFile>,
        cache: crate::peakcache::CacheHandle,
    ) {
        let private_open: bool = cache.is_unlocked();
        if !private_open {
            let _ = self.events.send(MusicFolderEvent::CarriedOver {
                result: None,
                levels: self.current_levels(),
            });
            return;
        }
        let mut abs_paths: Vec<PathBuf> = Vec::with_capacity(files.len());
        for file in &files {
            abs_paths.push(crate::music_folder_library_service::path_from_below_root(
                &self.opened_folder,
                &file.path,
            ));
        }
        let decisions: Vec<Option<Decision>> = cache.decisions_for_paths(&abs_paths);
        let mut levels: Vec<Measurement> = Vec::new();
        for (index, decision) in decisions.into_iter().enumerate() {
            let Some(found) = decision else {
                continue;
            };
            let Some(file) = files.get(index) else {
                continue;
            };
            levels.push(Measurement {
                file: file.clone(),
                decision: found,
                content_id: None,
            });
        }
        let missing: Vec<Measurement> = self.missing_from_facts(levels);
        let empty: bool = missing.is_empty();
        let _added = self.library.carry_over_private_levels(&missing);
        let shared_result = if empty && self.library.pending_fact_count() == 0 {
            shared::FlushResult {
                written: Vec::new(),
                failure: None,
                kept: Vec::new(),
            }
        } else {
            self.library.flush_facts()
        };
        let result = self.facts_result(shared_result);
        let report: Option<FlushResult> = if result.written.is_empty() && result.failure.is_none() {
            None
        } else {
            Some(result)
        };
        let _ = self.events.send(MusicFolderEvent::CarriedOver {
            result: report,
            levels: self.current_levels(),
        });
    }
}
