//! Controller work between worker messages:
//! draining measured levels into the facts,
//! retrying a look,
//! carrying private-cache levels over,
//! applying watcher and rescan files,
//! and telling the notifier and Settings about write failures.

/// Import the names of the parent music-folder module.
use super::*;

/// Methods of `MusicFolderStart` that need only its own fields.
impl MusicFolderStart {
    /// What:
    /// `record_measured` sends every drained measurement to the worker as one batch.
    /// Why:
    /// measured levels belong in the library facts and cost one message,
    /// not one per track.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function recordMeasured(): void { ... }
    /// ```
    pub(crate) fn record_measured(&mut self) {
        // What:     Take the measured entries out of the shared list.
        // Why:      they are sent once and never twice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const taken = measured.splice(0);
        // ```
        let taken: Vec<(PathBuf, Decision)> = match self.measured.lock() {
            Ok(mut guard) => std::mem::take(&mut *guard),
            Err(_) => Vec::new(),
        };
        if taken.is_empty() {
            return;
        }
        let Some(root) = self.root.clone() else {
            return;
        };
        let Some(library) = self.library.as_ref() else {
            return;
        };
        let mut files: Vec<(ObservedFile, Decision)> = Vec::with_capacity(taken.len());
        for (path, decision) in taken {
            let Some(relative) = path_below_root(&root, &path) else {
                continue;
            };
            let meta = match std::fs::metadata(&path) {
                Ok(meta) => meta,
                Err(_) => continue,
            };
            let modified = match meta.modified() {
                Ok(time) => time,
                Err(_) => continue,
            };
            files.push((
                ObservedFile {
                    path: relative,
                    size: meta.len(),
                    time_nanos: crate::peakcache::system_time_ns(modified),
                },
                decision,
            ));
        }
        if !files.is_empty()
            && let Err(error) = library.record_measurements(files)
        {
            tracing::warn!(?error, "could not send measured levels to the music-folder worker");
        }
    }
}

/// Methods the controller gains for facts writes and carry-over.
impl Controller {
    /// Build the OpenRequest for one folder.
    pub(crate) fn open_request(
        &self,
        root: &Path,
    ) -> Option<OpenRequest> {
        let (app_folder, home_folder) = self.cache_paths()?;
        return Some(OpenRequest {
            opened_folder: root.to_path_buf(),
            app_folder,
            home_folder,
            identity: crate::peakcache::cache_identity(),
        });
    }

    /// Send every held fact change of the open library before another opens.
    pub(crate) fn flush_before_switch(&mut self) {
        self.music_folder_start.record_measured();
        if let Some(library) = self.music_folder_start.library.as_ref() {
            let _ = library.flush_facts();
        }
    }

    /// Ask the worker to write held facts at the next poll.
    pub(crate) fn request_facts_flush(&mut self) {
        self.music_folder_start.flush_wanted = true;
    }

    /// Forget the previous library's look and carry-over state for one opened folder.
    pub(crate) fn reset_music_folder_start(
        &mut self,
        root: &Path,
    ) {
        self.music_folder_start.root = Some(root.to_path_buf());
        self.music_folder_start.last_observed.clear();
        self.music_folder_start.carried_over.clear();
        self.music_folder_start.carry_over_in_flight = false;
        self.music_folder_start.look_retry = None;
        self.music_folder_start.look_retries = 0;
        self.music_folder_start.flush_wanted = false;
        self.music_folder_start.cache_folder = None;
    }

    /// Work the controller does on its own thread between worker messages.
    pub(crate) fn poll_music_folder_work(&mut self) {
        self.music_folder_start.record_measured();
        if self.music_folder_start.flush_wanted {
            self.music_folder_start.flush_wanted = false;
            if let Some(library) = self.music_folder_start.library.as_ref()
                && let Err(error) = library.flush_facts()
            {
                tracing::warn!(?error, "could not ask the music-folder worker to write the facts");
            }
        }
        // What:     Retry a dropped look once no newer change arrived.
        // Why:      changes reported during the look bumped the generation;
        //           a settled generation lets the look's result be taken.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (lookRetry && lookRetry.generation === rescanGeneration && lookRetries < MAX) { beginLook(root); lookRetries++; }
        // ```
        if let Some((root, generation)) = self.music_folder_start.look_retry.clone()
            && self.music_folder_start.look.is_none()
            && generation == self.music_folder_start.rescan_generation
        {
            self.music_folder_start.look_retry = None;
            self.music_folder_start.look_retries =
                self.music_folder_start.look_retries.wrapping_add(1);
            self.begin_look(&root);
        }
        self.maybe_carry_over();
    }

    /// Ask the worker to take the private cache's levels over for the observed files.
    fn maybe_carry_over(&mut self) {
        let Some(root) = self.music_folder_start.root.clone() else {
            return;
        };
        if self.music_folder_start.carry_over_in_flight
            || self.music_folder_start.carried_over.contains(&root)
            || self.music_folder_start.last_flush_failure.is_some()
            || self.music_folder_start.last_observed.is_empty()
            || !self.peaks.is_unlocked()
        {
            return;
        }
        let Some(library) = self.music_folder_start.library.as_ref() else {
            return;
        };
        let files: Vec<ObservedFile> = self.music_folder_start.last_observed.clone();
        self.music_folder_start.carry_over_in_flight = true;
        if let Err(error) = library.carry_over_from_private(files, self.peaks.clone()) {
            self.music_folder_start.carry_over_in_flight = false;
            tracing::warn!(?error, "could not ask the music-folder worker to carry private levels over");
        }
    }

    /// Apply the files a full rescan walk saw to the library facts.
    pub(crate) fn submit_rescan_facts(
        &mut self,
        root: &Path,
        observed: Vec<ObservedFile>,
        removed: Vec<Vec<u8>>,
    ) {
        let _ = root;
        if observed.is_empty() && removed.is_empty() {
            return;
        }
        let Some(library) = self.music_folder_start.library.as_ref() else {
            return;
        };
        if let Err(error) = library.apply_changes(observed.clone(), removed, current_day()) {
            tracing::warn!(?error, "could not send the rescan's files to the music-folder worker");
            return;
        }
        self.music_folder_start.last_observed = observed;
    }

    /// Apply the watcher's named paths to the library facts without a walk.
    pub(crate) fn submit_watcher_changes(
        &mut self,
        root: &Path,
        dirty: &crate::change_set::DirtyPaths,
    ) {
        if self.music_folder_start.library.is_none() {
            return;
        }
        let mut changed: Vec<ObservedFile> = Vec::new();
        let mut removed: Vec<Vec<u8>> = Vec::new();
        let rows: Vec<(PathBuf, bool)> = dirty.sorted();
        for (path, _structural) in rows {
            let Ok(meta) = std::fs::symlink_metadata(&path) else {
                if let Some(relative) = path_below_root(root, &path) {
                    removed.push(relative);
                }
                continue;
            };
            if meta.is_dir() {
                continue;
            }
            let Ok(modified) = meta.modified() else {
                continue;
            };
            let Some(relative) = path_below_root(root, &path) else {
                continue;
            };
            changed.push(ObservedFile {
                path: relative,
                size: meta.len(),
                time_nanos: crate::peakcache::system_time_ns(modified),
            });
        }
        if changed.is_empty() && removed.is_empty() {
            return;
        }
        let Some(library) = self.music_folder_start.library.as_ref() else {
            return;
        };
        if let Err(error) = library.apply_changes(changed, removed, current_day()) {
            tracing::warn!(?error, "could not send the watcher's changes to the music-folder worker");
        }
    }

    /// Handle one facts write result:
    /// tell the notifier and Settings,
    /// keep the levels,
    /// or clear them.
    pub(crate) fn note_flush_outcome(
        &mut self,
        result: &crate::music_folder_library_service::FlushResult,
    ) {
        let Some(failure) = result.failure.as_ref() else {
            if !result.written.is_empty() {
                self.note_write_worked();
            }
            return;
        };
        tracing::warn!(
            situation = ?failure.situation,
            kept = result.kept.len(),
            "music-folder facts flush failed; the records stay in the private cache"
        );
        self.music_folder_start.last_flush_failure = Some(failure.clone());
        let folder: PathBuf = match self.music_folder_start.cache_folder.clone() {
            Some(found) => found,
            None => match self.music_folder_start.root.clone() {
                Some(root) => root,
                None => PathBuf::new(),
            },
        };
        #[cfg(not(test))]
        if self.music_folder_start.notifier.is_none() {
            let identity = crate::analysis_notification::Identity {
                desktop_entry: crate::identity::APP_ID.to_string(),
                app_name: "Music Player".to_string(),
                app_icon: env!("CARGO_PKG_NAME").to_string(),
            };
            self.music_folder_start.notifier = Some(FolderWriteNotifier::spawn(
                crate::folder_write_notification::FolderWriteNotificationConfig::session(identity),
            ));
        }
        if let Some(notifier) = self.music_folder_start.notifier.as_ref() {
            notifier.notify(&folder, failure);
        }
        self.emit(Update::FolderWriteNotice(Some(crate::folder_write_notice::notice_view(failure))));
        let Some(root) = self.music_folder_start.root.clone() else {
            return;
        };
        // What:     Keep every fact that could not be written in the private cache.
        // Why:      the actor holds writes while it is closed and counts them once open.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const fact of result.kept) peaks.upsertPath(abs(root, fact.path), decisionOf(fact));
        // ```
        for fact in &result.kept {
            let (Some(gain), Some(peak), Some(kind)) =
                (fact.gain, fact.measured_peak, fact.decision_kind)
            else {
                continue;
            };
            let abs: PathBuf = path_from_below_root(&root, &fact.path);
            let decision = truepeak_core::Decision {
                gain,
                kind,
                measured_peak: peak,
                duration_secs: fact.duration_secs.unwrap_or(0.0),
            };
            self.peaks.upsert_path(&abs, decision);
        }
    }

    /// Tell the notifier and Settings that a write worked.
    pub(crate) fn note_write_worked(&mut self) {
        self.music_folder_start.last_flush_failure = None;
        let folder: PathBuf = match self.music_folder_start.cache_folder.clone() {
            Some(found) => found,
            None => match self.music_folder_start.root.clone() {
                Some(root) => root,
                None => PathBuf::new(),
            },
        };
        if let Some(notifier) = self.music_folder_start.notifier.as_ref() {
            notifier.write_worked(&folder);
        }
        self.emit(Update::FolderWriteNotice(None));
    }
}
