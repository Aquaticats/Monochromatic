//! Known facts map and gain table helpers for the music-folder library.

/// Import the parent controller types and helpers.
use super::*;
/// Import the disk reader that observed the refresh plan.
use crate::disk_view::RealDisk;
/// Import the look report shape.
use truepeak_core::facts_of_a_library::LookReport;

/// Known facts map and gain table helpers on the controller.
impl Controller {
    /// Record the library file's launch entries as the known facts rows show from.
    /// Why:
    /// rows whose facts are known are reported from there without asking the private cache or opening files.
    pub(crate) fn remember_launch_facts(
        &mut self,
        root: &Path,
        entries: &[LaunchEntry],
    ) {
        let mut facts = match self.music_folder_start.known_facts.lock() {
            Ok(guard) => guard,
            Err(_) => return,
        };
        let root_prefix = root.to_path_buf();
        let mut stale: Vec<PathBuf> = Vec::new();
        for path in facts.keys() {
            if path.starts_with(&root_prefix) {
                stale.push(path.clone());
            }
        }
        for path in stale {
            facts.remove(&path);
        }
        for entry in entries {
            let path = path_from_below_root(root, &entry.path);
            facts.insert(path, crate::sweep_report::KnownFact {
                duration_secs: entry.duration_secs,
                level: entry.level,
            });
        }
    }

    /// Put the cache levels into the gain table before a track can start.
    pub(crate) fn remember_levels(
        &mut self,
        root: &Path,
        levels: &[(Vec<u8>, Level)],
    ) {
        let gains = absolute_gains(root, levels);
        self.peaks.record_gains(&gains);
        let mut known: HashSet<PathBuf> = HashSet::new();
        for (path, level) in levels {
            let absolute = path_from_below_root(root, path);
            known.insert(absolute.clone());
            if let Ok(mut facts) = self.music_folder_start.known_facts.lock() {
                let entry = facts.entry(absolute).or_insert(crate::sweep_report::KnownFact {
                    duration_secs: None,
                    level: None,
                });
                entry.level = Some(*level);
            }
        }
        self.music_folder_start.known_level_paths = known;
    }


    /// Send the refresh plan's audio changes to the library facts.
    /// Why:
    /// one look serves both the queue edit and the facts,
    /// off the disk.
    pub(crate) fn submit_plan_facts(&mut self, root: &Path, plan: &crate::change_plan::Plan, disk: &RealDisk) {
        let observed_metadata = disk.observed();
        let mut removed_paths: Vec<PathBuf> = Vec::new();
        {
            let tracks = self.queue.tracks();
            for range in &plan.removed {
                for path in &tracks[range.clone()] {
                    removed_paths.push(path.clone());
                }
            }
        }
        let mut changed_paths: Vec<PathBuf> = Vec::new();
        for path in plan.added.iter().chain(plan.touched.iter()) {
            changed_paths.push(path.clone());
        }
        self.submit_watcher_changes(root, &changed_paths, &removed_paths, &observed_metadata);
    }

    /// Apply one look report's changed and removed paths to the known facts map.
    /// Why:
    /// changed files must not keep their old known level for a sweep.
    pub(crate) fn apply_look_facts<E>(&mut self, report: Result<LookReport, E>, levels: &[(Vec<u8>, Level)]) {
        let root: Option<PathBuf> = self.music_folder_start.root.clone();
        if let Some(applied_root) = root {
            if let (Ok(applied), Ok(mut facts)) = (&report, self.music_folder_start.known_facts.lock()) {
                for relative in applied.changed.iter().chain(applied.gone.iter()).chain(applied.dropped.iter()) {
                    facts.remove(&path_from_below_root(&applied_root, relative));
                }
            }
            self.remember_levels(&applied_root, levels);
        }
    }
}
