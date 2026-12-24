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
        let taken: Vec<(PathBuf, crate::sweep_report::FileStamp, Decision)> = match self.measured.lock() {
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
        for (path, stamp, decision) in taken {
            let Some(relative) = path_below_root(&root, &path) else {
                continue;
            };
            if let Ok(mut facts) = self.known_facts.lock() {
                facts.insert(path.clone(), crate::sweep_report::KnownFact {
                    duration_secs: Some(decision.duration_secs),
                    level: Some(truepeak_core::facts_of_a_library::Level {
                        gain: decision.gain,
                        measured_peak: decision.measured_peak,
                        kind: decision.kind,
                    }),
                });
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

    /// Forget the previous library's look and carry-over state for one opened folder.
    pub(crate) fn reset_music_folder_start(
        &mut self,
        root: &Path,
    ) {
        self.music_folder_start.root = Some(root.to_path_buf());
        self.music_folder_start.last_observed.clear();
        self.music_folder_start.look_retry = None;
        self.music_folder_start.look_retries = 0;
        self.music_folder_start.wake_feed = None;
        self.music_folder_start.listing_settling = None;
        self.music_folder_start.first_restore = None;
        self.music_folder_start.place_awaiting_the_walk = None;
        self.music_folder_start.flush_wanted = false;
        self.music_folder_start.folder_writable = None;
        self.music_folder_start.warned_by_listening = false;
        self.music_folder_start.private_levels.store(true, std::sync::atomic::Ordering::Release);
        self.music_folder_start.measurement_wanted = false;
        self.music_folder_start.deferred_peak_path = None;
        self.music_folder_start.kept_in_private.clear();
        self.replace_known_facts(std::collections::HashMap::new());
        self.music_folder_start.sweep_started = false;
        self.music_folder_start.cache_folder = None;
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
            tracing::warn!(?error, "could not send the rescan's files to the music-folder worker");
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
            tracing::warn!(?error, "could not send the watcher's changes to the music-folder worker");
        }
    }

    /// Handle one facts write result:
    /// tell the notifier and Settings,
    /// remember whether the folder can be written,
    /// keep levels in the private cache on failure,
    /// and measure missing levels when the folder can be written again.
    pub(crate) fn note_flush_outcome(
        &mut self,
        result: &crate::music_folder_library_service::FlushResult,
    ) {
        // A write that failed because the folder left is no fault of the folder's, and is told as that instead.
        if self.music_folder_start.folder_gone && result.failure.is_some() {
            self.music_folder_start.flush_wanted = true;
            return;
        }
        // A write that failed may be the drive leaving.
        if result.failure.is_some() {
            self.look_at_the_folder();
        }
        let was_writable: Option<bool> = self.music_folder_start.folder_writable;
        let Some(failure) = result.failure.as_ref() else {
            if result.written.is_empty() {
                // An answer with nothing written proves nothing and says nothing.
                // The first one still lets measuring begin: no write has failed.
                if was_writable.is_none() {
                    self.go_on_as_a_folder_that_takes_writes(false, self.peaks.is_asleep());
                }
                return;
            }
            self.remember_refusal(false);
            self.note_a_write_that_worked();
            return;
        };
        // The person pressed eject and the write lost the race against it:
        // the folder refuses nothing, the records are kept and nothing is told.
        if self.an_eject_was_announced() {
            tracing::info!("a write did not reach the ejected drive; it is kept");
            return;
        }
        tracing::warn!(
            situation = ?failure.situation,
            kept = result.kept.len(),
            "music-folder facts flush failed; the records stay in the private cache"
        );
        // A warning a facts write raised is not taken back by a listening write that works.
        self.music_folder_start.warned_by_listening = false;
        self.note_a_refused_write(failure);
        let Some(root) = self.music_folder_start.root.clone() else {
            return;
        };
        for fact in &result.kept {
            let (Some(gain), Some(peak), Some(kind)) =
                (fact.gain, fact.measured_peak, fact.decision_kind)
            else {
                continue;
            };
            let abs: PathBuf = path_from_below_root(&root, &fact.path);
            if !self.music_folder_start.kept_in_private.insert(abs.clone()) {
                continue;
            }
            let decision = truepeak_core::Decision {
                gain,
                kind,
                measured_peak: peak,
                duration_secs: fact.duration_secs.unwrap_or(0.0),
            };
            self.peaks.upsert_path(&abs, decision);
        }
    }

    /// Take a write that did not reach the folder as the folder refusing:
    /// keep levels private,
    /// warn once and say so in Settings.
    pub(crate) fn note_a_refused_write(
        &mut self,
        failure: &crate::folder_write_failure::FolderWriteFailureNotice,
    ) {
        self.music_folder_start.folder_writable = Some(false);
        // Before anything is put into the private cache below: a sleeping one takes nothing.
        self.wake_private_cache();
        self.remember_refusal(true);
        self.music_folder_start
            .private_levels
            .store(true, std::sync::atomic::Ordering::Release);
        if let Some(path) = self.music_folder_start.deferred_peak_path.take()
            && let Some(spec) = self.spec.as_ref()
        {
            let copy = crate::decode::AudioSpec {
                rate: spec.rate,
                channels: spec.channels,
                duration_secs: spec.duration_secs,
            };
            self.prepare_peak_for_path(&path, copy);
        }
        self.music_folder_start.last_flush_failure = Some(failure.clone());
        let folder: PathBuf = match self.music_folder_start.cache_folder.clone() {
            Some(found) => found,
            None => match self.music_folder_start.root.clone() {
                Some(root) => root,
                None => PathBuf::new(),
            },
        };
        if let Some(notifier) = self.music_folder_start.notifier.as_ref() {
            notifier.notify(&folder, failure);
        }
        self.emit(Update::FolderWriteNotice(Some(crate::folder_write_notice::notice_view(failure))));
    }

    /// A write reached the folder:
    /// it takes writes again,
    /// and any warning is over.
    pub(crate) fn note_a_write_that_worked(&mut self) {
        let was_refused: bool = self.music_folder_start.folder_writable == Some(false);
        self.music_folder_start.warned_by_listening = false;
        self.music_folder_start.kept_in_private.clear();
        self.note_write_worked();
        self.go_on_as_a_folder_that_takes_writes(was_refused, true);
    }

    /// Measuring and waiting work go on for a folder that takes writes,
    /// as far as anyone knows.
    /// `into_the_folder` says that new levels may leave the private cache.
    fn go_on_as_a_folder_that_takes_writes(
        &mut self,
        was_refused: bool,
        into_the_folder: bool,
    ) {
        self.music_folder_start.folder_writable = Some(true);
        if into_the_folder {
            self.music_folder_start
                .private_levels
                .store(false, std::sync::atomic::Ordering::Release);
        }
        let measurement_wanted = self.music_folder_start.measurement_wanted;
        if let Some(path) = self.music_folder_start.deferred_peak_path.take()
            && let Some(spec) = self.spec.as_ref()
        {
            let copy = crate::decode::AudioSpec {
                rate: spec.rate,
                channels: spec.channels,
                duration_secs: spec.duration_secs,
            };
            self.prepare_peak_for_path(&path, copy);
        }
        if was_refused || measurement_wanted {
            self.start_queue_measurement();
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
