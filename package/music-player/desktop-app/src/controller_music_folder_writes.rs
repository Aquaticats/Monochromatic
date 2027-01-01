//! Controller work between worker messages:
//! draining measured levels into the facts,
//! retrying a look,
//! carrying private-cache levels over,
//! and applying watcher and rescan files.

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
        let taken: Vec<(PathBuf, crate::sweep_report::FileStamp, Decision)> =
            match self.measured.lock() {
                Ok(mut guard) => std::mem::take(&mut *guard),
                Err(_) => Vec::new(),
            };
        if taken.is_empty() {
            return;
        }
        let root = self.root.clone();
        let mut files: Vec<(ObservedFile, Decision)> = Vec::with_capacity(taken.len());
        for (path, stamp, decision) in taken {
            // The facts take every decision first, so the known gain is current before any reader asks.
            if let Ok(mut facts) = self.known_facts.lock() {
                facts.insert(
                    &path,
                    crate::sweep_report::KnownFact {
                        duration_secs: Some(decision.duration_secs),
                        level: Some(truepeak_core::facts_of_a_library::Level {
                            gain: decision.gain,
                            measured_peak: decision.measured_peak,
                            kind: decision.kind,
                        }),
                    },
                );
            }
            let Some(root_path) = root.as_deref() else {
                continue;
            };
            let Some(relative) = path_below_root(root_path, &path) else {
                continue;
            };
            if self.library.is_none() {
                continue;
            }
            files.push((
                ObservedFile {
                    path: relative,
                    size: stamp.size,
                    time_nanos: stamp.time_nanos,
                },
                decision,
            ));
        }
        if !files.is_empty()
            && let Some(library) = self.library.as_ref()
            && let Err(error) = library.record_measurements(files)
        {
            tracing::warn!(
                ?error,
                "could not send measured levels to the music-folder worker"
            );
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
            saved_folder: None,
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

    /// Forget the previous library's look and carry-over state for one opened folder,
    /// or for a list of opened songs when `root` is `None`.
    pub(crate) fn reset_music_folder_start(
        &mut self,
        root: Option<&Path>,
    ) {
        // A list is another source beside a folder, so the window is told in both directions.
        // At the launch's first source neither a folder nor a list was open yet.
        let was_a_list: bool = self.source_is_opened_songs;
        let is_a_list: bool = root.is_none();
        let had_a_source: bool = self.music_folder_start.root.is_some() || was_a_list;
        let changed: bool =
            self.music_folder_start.root.as_deref() != root || (was_a_list && is_a_list);
        if had_a_source && changed {
            self.emit(Update::AnotherFolderOpened);
        }
        self.music_folder_start.root = root.map(Path::to_path_buf);
        if is_a_list {
            // A list begins no listing for the private cache, so the walk under way still ends its own.
            self.the_source_is_a_list_now();
        } else {
            self.the_source_is_a_folder_now();
            // The walks of the folder before hold the old flag and end; the next ones get a new one.
            self.music_folder_start
                .left_behind
                .store(true, std::sync::atomic::Ordering::Release);
            self.music_folder_start.left_behind =
                Arc::new(std::sync::atomic::AtomicBool::new(false));
        }
        self.music_folder_start.last_observed.clear();
        self.music_folder_start.look_retry = None;
        self.music_folder_start.look_retries = 0;
        self.music_folder_start.look_planned_off_thread = false;
        self.music_folder_start.wake_feed = None;
        self.music_folder_start.listing_settling = None;
        self.music_folder_start.first_restore = None;
        self.music_folder_start.place_awaiting_the_walk = None;
        self.music_folder_start.flush_wanted = false;
        self.music_folder_start.folder_writable = None;
        self.music_folder_start.warned_by_listening = false;
        self.music_folder_start.retry_writes_due_nanos = None;
        self.music_folder_start
            .private_levels
            .store(true, std::sync::atomic::Ordering::Release);
        self.music_folder_start.measurement_wanted = false;
        self.music_folder_start.deferred_peak_path = None;
        self.music_folder_start.kept_in_private.clear();
        self.music_folder_start.sweep_started = false;
        self.music_folder_start.cache_folder = None;
        self.music_folder_start.folder_gone = false;
    }

    /// Work the controller does on its own thread between worker messages.
    pub(crate) fn poll_music_folder_work(&mut self) {
        self.music_folder_start.record_measured();
        // A write wanted while the folder is away waits for its return.
        if self.music_folder_start.flush_wanted && !self.music_folder_start.folder_gone {
            self.music_folder_start.flush_wanted = false;
            if let Some(library) = self.music_folder_start.library.as_ref()
                && let Err(error) = library.flush_facts()
            {
                tracing::warn!(
                    ?error,
                    "could not ask the music-folder worker to write the facts"
                );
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
        // A test keeps a copy of what was sent; the app moves the list to the worker without one,
        // and so does a test that measures the turns.
        #[cfg(test)]
        if !self.folder_questions.answers_are_polled_in_a_test {
            self.music_folder_start.last_observed = observed.clone();
        }
        if let Err(error) = library.apply_changes(observed, removed, current_day()) {
            tracing::warn!(
                ?error,
                "could not send the rescan's files to the music-folder worker"
            );
            return;
        }
    }

    /// Apply the refresh plan's audio changes to the library facts from metadata the plan already read.
    /// Why:
    /// no disk call runs on the controller thread and no cover picture,
    /// text or partial file enters the facts.
    pub(crate) fn submit_watcher_changes(
        &mut self,
        root: &Path,
        changed_paths: &[PathBuf],
        removed_paths: &[PathBuf],
        observed: &std::collections::HashMap<PathBuf, (u64, i128)>,
    ) {
        if self.music_folder_start.library.is_none() {
            return;
        }
        let mut changed: Vec<ObservedFile> = Vec::new();
        let mut removed: Vec<Vec<u8>> = Vec::new();
        for path in changed_paths {
            if !crate::playback::is_audio_file(path) {
                continue;
            }
            let Some((size, time_nanos)) = observed.get(path) else {
                continue;
            };
            let Some(relative) = path_below_root(root, path) else {
                continue;
            };
            changed.push(ObservedFile {
                path: relative,
                size: *size,
                time_nanos: *time_nanos,
            });
        }
        for path in removed_paths {
            if !crate::playback::is_audio_file(path) {
                continue;
            }
            if let Some(relative) = path_below_root(root, path) {
                removed.push(relative);
            }
        }
        if changed.is_empty() && removed.is_empty() {
            return;
        }
        let Some(library) = self.music_folder_start.library.as_ref() else {
            return;
        };
        if let Err(error) = library.apply_changes(changed, removed, current_day()) {
            tracing::warn!(
                ?error,
                "could not send the watcher's changes to the music-folder worker"
            );
        }
    }
}

/// What a write into the folder says about it,
/// and who is told.
#[path = "controller_folder_write_outcome.rs"]
mod outcome;
